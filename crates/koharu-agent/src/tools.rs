//! Koharu's tools on the open project, as rig's own tools: the scene's
//! queries but its undo history, which an agent can't act on, an edit of the
//! scene's ops, the pipeline's run, wait, stop, and unload, and a look at a
//! page. The in-app agent registers them with rig, and the MCP server serves
//! the same set to outside agents. A call finds the open project in the tool
//! context it runs with. The app adds its own tools to the set, which find
//! the project the same way.

use std::{collections::BTreeSet, io::Cursor, sync::Arc, time::Duration};

use base64::Engine as _;
use image::{
    DynamicImage, ImageFormat, Rgba, RgbaImage,
    imageops::{self, FilterType},
};
use koharu_pipeline::{Event, Pipeline, Request, RunId, Stage, Target};
use koharu_renderer::{Finding, PreflightCache, PreflightSeverity, Renderer};
use koharu_scene::{Bounds, Change, LayerId, Op, PageId, Query, Revision, Session, Transform};
use kurbo::{BezPath, Shape as _};
use parking_lot::Mutex;
use rig_agent::tool::ToolSet;
use rig_core::{
    completion::{
        ToolAnnotations,
        message::{ImageMediaType, ToolResultContent},
    },
    tool::{Tool, ToolContext, ToolExecutionError, validate::validate},
};
use schemars::{JsonSchema, generate::SchemaSettings};
use serde::Deserialize;
use serde_json::{Value, json};

/// How long `wait` waits for a run to end, so an agent following a run
/// doesn't spend a turn on every look, as Codex waits on a long command for
/// up to 30 seconds before it answers.
const WAIT: Duration = Duration::from_secs(30);

/// The longer side of what `view` shows, as translation's sight is.
const SIGHT: u32 = 1280;

/// What the tools work on: one open project, with the pipeline that runs its
/// stages and the renderer that draws its pages.
#[derive(Clone)]
pub struct Tools {
    session: Arc<Mutex<Session>>,
    pipeline: Pipeline,
    renderer: Renderer,
    preflight: Arc<Mutex<PreflightCache>>,
}

impl Tools {
    /// The tools on `session`, running stages on `pipeline` and drawing pages
    /// with `renderer`.
    pub fn new(
        session: Arc<Mutex<Session>>,
        pipeline: Pipeline,
        renderer: Renderer,
        preflight: Arc<Mutex<PreflightCache>>,
    ) -> Self {
        Self {
            session,
            pipeline,
            renderer,
            preflight,
        }
    }

    /// The agent's own tools, the same whichever project is open.
    pub fn toolset() -> ToolSet {
        let mut tools = ToolSet::default();
        tools.add_tool(GetProject);
        tools.add_tool(GetPage);
        tools.add_tool(GetLayer);
        tools.add_tool(Preflight);
        tools.add_tool(Edit);
        tools.add_tool(Run);
        tools.add_tool(Wait);
        tools.add_tool(Stop);
        tools.add_tool(Unload);
        tools.add_tool(View);
        tools
    }

    pub fn session(&self) -> &Arc<Mutex<Session>> {
        &self.session
    }

    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }

    /// Scan a consistent snapshot without holding the document during layout.
    pub fn check_texts(
        &self,
        pages: Option<&[PageId]>,
    ) -> anyhow::Result<(Revision, Vec<Finding>)> {
        let mut cache = self.preflight.lock();
        let (project, revision) = {
            let session = self.session.lock();
            (session.project(), session.revision())
        };
        Ok((revision, cache.scan(&self.renderer, project, pages)?))
    }

    /// The context a call on this project runs with.
    pub fn tool_context(&self) -> ToolContext {
        ToolContext::default().with_scope(Arc::new(self.clone()))
    }

    /// The project's outline, which goes with each of the agent's requests.
    pub fn context(&self) -> anyhow::Result<Value> {
        let answer = self.session.lock().query(Query::GetProject)?;
        let mut project = serde_json::to_value(answer)?;
        outline(&mut project);
        Ok(project)
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PageArgs {
    /// The page.
    page: PageId,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct LayerArgs {
    /// The layer to read.
    layer: LayerId,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct EditArgs {
    /// What the edit does, for the undo menu.
    label: String,
    /// The ops, applied in order. A later op can refer to a page or layer an
    /// earlier one made by the `$label` it gave as `id`.
    ops: Vec<Op>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RunArgs {
    /// What the run works on.
    target: Target,
    /// The stages to run; each page's run in the order detect, recognize,
    /// inpaint, translate.
    stages: BTreeSet<Stage>,
    /// Detect sound effects on unmarked scans for this run only.
    sfx: Option<bool>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct WaitArgs {
    /// The run, as `run` answered it.
    run: RunId,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ViewArgs {
    /// The page.
    page: PageId,
    /// Imported scan only, before translation and clean-up.
    #[serde(default)]
    original: bool,
    /// Crop in page pixels. Omit for the whole page.
    region: Option<Bounds>,
}

// schemars leaves `properties` out of a struct without fields, and LM Studio
// refuses a request when one of its tools has none.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("properties" = {}))]
struct NoArgs {}

struct GetProject;

impl Tool for GetProject {
    const NAME: &'static str = "get_project";
    type Args = NoArgs;
    type Output = Value;
    type Error = ToolExecutionError;

    fn description(&self) -> String {
        "The project's pages in order, each with how many blocks it has and how many are translated."
            .to_owned()
    }

    fn parameters(&self) -> Value {
        schema::<NoArgs>()
    }

    fn annotations(&self) -> ToolAnnotations {
        ToolAnnotations::default().with_read_only(true)
    }

    async fn call(&self, context: &mut ToolContext, _: NoArgs) -> Result<Value, Self::Error> {
        query(context, Query::GetProject, outline).await
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PreflightArgs {
    /// Omit for the entire project.
    page: Option<PageId>,
    /// Skip this many findings from the same revision.
    #[serde(default)]
    offset: usize,
}

struct Preflight;

impl Tool for Preflight {
    const NAME: &'static str = "preflight";
    type Args = PreflightArgs;
    type Output = Value;
    type Error = ToolExecutionError;

    fn description(&self) -> String {
        "Read up to 50 findings. Info needs no fix. Recheck after requested fixes.".to_owned()
    }

    fn parameters(&self) -> Value {
        schema::<PreflightArgs>()
    }

    fn annotations(&self) -> ToolAnnotations {
        ToolAnnotations::default().with_read_only(true)
    }

    async fn call(
        &self,
        context: &mut ToolContext,
        args: PreflightArgs,
    ) -> Result<Value, Self::Error> {
        let tools = project(context)?;
        tokio::task::spawn_blocking(move || {
            let (revision, report) = tools.check_texts(args.page.as_ref().map(std::slice::from_ref)).map_err(failed)?;
            let total = report.len();
            let warnings = report.iter().filter(|f| f.severity == PreflightSeverity::Warning).count();
            let findings =
                &report[args.offset.min(total)..args.offset.saturating_add(50).min(total)];
            Ok(json!({"revision": revision, "total": total, "warnings": warnings, "findings": findings}))
        })
        .await
        .map_err(failed)?
    }
}

struct GetPage;

impl Tool for GetPage {
    const NAME: &'static str = "get_page";
    type Args = PageArgs;
    type Output = Value;
    type Error = ToolExecutionError;

    fn description(&self) -> String {
        "Size, scan and nested layers in reading order with source and translation. Paths show bounds; get_layer gives details."
            .to_owned()
    }

    fn parameters(&self) -> Value {
        schema::<PageArgs>()
    }

    fn annotations(&self) -> ToolAnnotations {
        ToolAnnotations::default().with_read_only(true)
    }

    async fn call(&self, context: &mut ToolContext, args: PageArgs) -> Result<Value, Self::Error> {
        let page = Query::GetPage { page: args.page };
        query(context, page, |page| sparse(&mut page["layers"])).await
    }
}

struct GetLayer;

impl Tool for GetLayer {
    const NAME: &'static str = "get_layer";
    type Args = LayerArgs;
    type Output = Value;
    type Error = ToolExecutionError;

    fn description(&self) -> String {
        "One layer with all its values, and what's inside it as get_page shows it.".to_owned()
    }

    fn parameters(&self) -> Value {
        schema::<LayerArgs>()
    }

    fn annotations(&self) -> ToolAnnotations {
        ToolAnnotations::default().with_read_only(true)
    }

    async fn call(&self, context: &mut ToolContext, args: LayerArgs) -> Result<Value, Self::Error> {
        let layer = Query::GetLayer { layer: args.layer };
        query(context, layer, |layer| sparse(&mut layer["children"])).await
    }
}

struct Edit;

impl Tool for Edit {
    const NAME: &'static str = "edit";
    type Args = EditArgs;
    type Output = Change;
    type Error = ToolExecutionError;

    fn description(&self) -> String {
        "Apply all ops as one undoable edit or none. Returns changes.".to_owned()
    }

    fn parameters(&self) -> Value {
        schema::<EditArgs>()
    }

    async fn call(&self, context: &mut ToolContext, args: EditArgs) -> Result<Change, Self::Error> {
        let tools = project(context)?;
        let edit = koharu_scene::Edit {
            label: args.label,
            ops: args.ops,
        };
        // On a blocking thread, an edit already applying finishes even when
        // the call is dropped, and it applies whole or not at all.
        tokio::task::spawn_blocking(move || tools.session.lock().apply(edit).map_err(failed))
            .await
            .map_err(failed)?
    }
}

impl RunArgs {
    fn request(self, tools: &Tools) -> Result<Request, ToolExecutionError> {
        let config = if let Some(enabled) = self.sfx {
            if !self.stages.contains(&Stage::Detect) {
                return Err(failed("sfx requires detect"));
            }
            // Detect replaces the page's panels, balloons and blocks. Asking to
            // include sound effects isn't permission to discard existing work.
            let project = tools.session.lock().project();
            let used = match &self.target {
                Target::Project => project.pages().any(|page| !page.layers.is_empty()),
                Target::Pages(ids) => ids
                    .iter()
                    .any(|&id| project.page(id).is_ok_and(|page| !page.layers.is_empty())),
                _ => return Err(failed("sfx needs pages")),
            };
            if used {
                return Err(failed(
                    "SFX detection replaces layers. Select unmarked scans only; do not retry detect.",
                ));
            }
            let mut config = tools.pipeline.config();
            config.detector.onomatopoeia = enabled;
            config.detector.unmarked_only = true;
            Some(config)
        } else {
            None
        };
        Ok(Request {
            target: self.target,
            stages: self.stages,
            config,
        })
    }
}

struct Run;

impl Tool for Run {
    const NAME: &'static str = "run";
    type Args = RunArgs;
    type Output = String;
    type Error = ToolExecutionError;

    fn description(&self) -> String {
        "Run stages in background; wait follows the returned id. Detect replaces existing layers."
            .to_owned()
    }

    fn parameters(&self) -> Value {
        schema::<RunArgs>()
    }

    async fn call(&self, context: &mut ToolContext, args: RunArgs) -> Result<String, Self::Error> {
        let tools = project(context)?;
        let request = args.request(&tools)?;
        let run = tools
            .pipeline
            .run(Arc::clone(&tools.session), request)
            .map_err(failed)?;
        Ok(run.0.to_string())
    }
}

struct Stop;

impl Tool for Stop {
    const NAME: &'static str = "stop";
    type Args = NoArgs;
    type Output = String;
    type Error = ToolExecutionError;

    fn description(&self) -> String {
        "Stop every run, running and queued. What they finished stays.".to_owned()
    }

    fn parameters(&self) -> Value {
        schema::<NoArgs>()
    }

    async fn call(&self, context: &mut ToolContext, _: NoArgs) -> Result<String, Self::Error> {
        project(context)?.pipeline.stop();
        Ok("Every run is stopped.".to_owned())
    }
}

struct Unload;

impl Tool for Unload {
    const NAME: &'static str = "unload";
    type Args = NoArgs;
    type Output = String;
    type Error = ToolExecutionError;

    fn description(&self) -> String {
        "Unload pipeline models after current GPU work. They reload on demand.".to_owned()
    }

    fn parameters(&self) -> Value {
        schema::<NoArgs>()
    }

    async fn call(&self, context: &mut ToolContext, _: NoArgs) -> Result<String, Self::Error> {
        project(context)?.pipeline.unload();
        Ok("The models unload once the GPU's current work ends.".to_owned())
    }
}

struct Wait;

impl Tool for Wait {
    const NAME: &'static str = "wait";
    type Args = WaitArgs;
    type Output = Vec<Event>;
    type Error = ToolExecutionError;

    fn description(&self) -> String {
        "Wait up to 30 seconds. Returns all stage events so far in order, including per-page failures, and the final outcome if finished.".to_owned()
    }

    fn parameters(&self) -> Value {
        schema::<WaitArgs>()
    }

    fn annotations(&self) -> ToolAnnotations {
        ToolAnnotations::default().with_read_only(true)
    }

    async fn call(
        &self,
        context: &mut ToolContext,
        args: WaitArgs,
    ) -> Result<Vec<Event>, Self::Error> {
        let tools = project(context)?;
        tools.pipeline.history(args.run, WAIT).await.map_err(failed)
    }
}

struct View;

impl Tool for View {
    const NAME: &'static str = "view";
    type Args = ViewArgs;
    type Output = ToolResultContent;
    type Error = ToolExecutionError;

    fn description(&self) -> String {
        "See a page or crop at 1280px. Use original for the scan before edits.".to_owned()
    }

    fn parameters(&self) -> Value {
        schema::<ViewArgs>()
    }

    fn annotations(&self) -> ToolAnnotations {
        ToolAnnotations::default().with_read_only(true)
    }

    async fn call(
        &self,
        context: &mut ToolContext,
        args: ViewArgs,
    ) -> Result<ToolResultContent, Self::Error> {
        let tools = project(context)?;
        let jpeg = tokio::task::spawn_blocking(move || {
            let mut frame = tools
                .renderer
                .render(&tools.session.lock(), args.page)
                .map_err(failed)?;
            let mut area = frame.area();
            if let Some(region) = args.region {
                area = area.intersect(region.into());
                if area.is_zero_area() {
                    return Err(failed("the region is outside the page"));
                }
            }
            if args.original {
                frame = frame
                    .background()
                    .ok_or_else(|| failed("the page has no scan"))?
                    .cropped();
            }
            seen(&frame.rasterize_rect(area.expand()).map_err(failed)?)
        })
        .await
        .map_err(failed)??;
        Ok(ToolResultContent::image_base64(
            jpeg,
            Some(ImageMediaType::JPEG),
            None,
        ))
    }
}

/// The open project the call runs on.
pub fn project(context: &ToolContext) -> Result<Arc<Tools>, ToolExecutionError> {
    context
        .scope::<Tools>()
        .ok_or_else(|| ToolExecutionError::other("no project is open"))
}

/// `query`'s answer, the project's own values, cut by `cut` to what a model
/// reads them for.
async fn query(
    context: &ToolContext,
    query: Query,
    cut: fn(&mut Value),
) -> Result<Value, ToolExecutionError> {
    let tools = project(context)?;
    tokio::task::spawn_blocking(move || {
        let answer = tools.session.lock().query(query).map_err(failed)?;
        let mut answer = serde_json::to_value(answer).map_err(failed)?;
        cut(&mut answer);
        Ok(answer)
    })
    .await
    .map_err(failed)?
}

/// Takes each page's size and scan out of a project, which the page's own
/// answer has: a scan's hash is half of what a page takes in every request.
fn outline(project: &mut Value) {
    for page in project["pages"].as_array_mut().into_iter().flatten() {
        if let Value::Object(page) = page {
            page.retain(|key, _| !matches!(key.as_str(), "size" | "background"));
        }
    }
}

/// Cuts layers to what each is, where it is, and what it says, as Figma's
/// `get_metadata` answers a layer tree: whole, one page's can take more than a
/// small model's context.
fn sparse(value: &mut Value) {
    match value {
        Value::Object(fields) => {
            for key in ["outline", "path"] {
                let path = fields.get(key).and_then(Value::as_str);
                if let Some(Ok(path)) = path.map(BezPath::from_svg) {
                    let bounds = path.bounding_box().expand();
                    let bounds = json!({
                        "x": bounds.x0, "y": bounds.y0,
                        "width": bounds.width(), "height": bounds.height(),
                    });
                    fields.remove(key);
                    fields.insert("bounds".to_owned(), bounds);
                }
            }
            // A span's attributes are its marks, so only a layer's go.
            let layer = fields.contains_key("kind");
            fields.retain(|key, value| match key.as_str() {
                "attributes" | "mask" | "cleanup" if layer => false,
                "transform" => *value != json!(Transform::default()),
                _ => !value.is_null(),
            });
            fields.values_mut().for_each(sparse);
        }
        Value::Array(values) => values.iter_mut().for_each(sparse),
        _ => {}
    }
}

/// `error` as the model sees it, word for word: rig shows a model only the
/// kind of an error it wasn't handed as a tool error.
pub fn failed(error: impl ToString) -> ToolExecutionError {
    ToolExecutionError::other(error.to_string())
}

/// What the model is told when `arguments` don't fit `schema`.
pub(crate) fn refusal(schema: &Value, arguments: &Value) -> Option<String> {
    let problems = validate(schema, arguments).err()?;
    let problems = problems
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("; ");
    Some(format!(
        "the arguments don't fit the tool's schema: {problems}"
    ))
}

/// `T`'s schema with every subschema inlined: some providers refuse a tool
/// schema that refers to definitions. It names no meta-schema, which a model
/// has no use for and every tool would repeat.
pub fn schema<T: JsonSchema>() -> Value {
    let mut schema = SchemaSettings::draft2020_12()
        .with(|settings| {
            settings.inline_subschemas = true;
            settings.meta_schema = None;
        })
        .into_generator()
        .into_root_schema_for::<T>();
    // The Rust argument type name repeats the tool name on every turn.
    schema.remove("title");
    serde_json::to_value(schema).unwrap_or_default()
}

/// `drawn` as the model sees it: over white, scaled to `SIGHT`, as a JPEG in
/// base 64.
fn seen(drawn: &RgbaImage) -> Result<String, ToolExecutionError> {
    let (width, height) = drawn.dimensions();
    let mut view = RgbaImage::from_pixel(width, height, Rgba([255; 4]));
    imageops::overlay(&mut view, drawn, 0, 0);
    let view = DynamicImage::ImageRgba8(view);
    let view = if width.max(height) > SIGHT {
        view.thumbnail(SIGHT, SIGHT)
    } else {
        view.resize(SIGHT, SIGHT, FilterType::CatmullRom)
    };
    let mut bytes = Vec::new();
    DynamicImage::ImageRgb8(view.to_rgb8())
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Jpeg)
        .map_err(failed)?;
    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}

#[cfg(test)]
mod tests {
    use image::Rgb;
    use koharu_pipeline::PipelineConfig;
    use koharu_scene::{Background, Created, Hash, Ref};
    use rig_core::completion::message::DocumentSourceKind;
    use serde_json::json;

    use super::*;

    /// Tools on an empty project, with the pipeline and renderer at their
    /// defaults.
    fn open() -> (tempfile::TempDir, Tools) {
        let dir = tempfile::tempdir().expect("a folder");
        let session = Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())
            .expect("a project");
        let tools = Tools::new(
            Arc::new(Mutex::new(session)),
            Pipeline::new(PipelineConfig::default()),
            Renderer::new(),
            Arc::default(),
        );
        (dir, tools)
    }

    fn add_page(tools: &Tools, width: u32, height: u32) -> PageId {
        let op = json!({"op": "add_page", "index": 0, "size": {"width": width, "height": height}});
        let change = tools
            .session
            .lock()
            .apply(koharu_scene::Edit {
                label: "test".to_owned(),
                ops: vec![serde_json::from_value(op).expect("an op")],
            })
            .expect("a page");
        match change.created.first() {
            Some(Created::Page { id, .. }) => *id,
            _ => panic!("{change:?}"),
        }
    }

    /// Some providers refuse a tool schema that refers to definitions.
    #[test]
    fn every_tool_schema_is_inlined() {
        for definition in Tools::toolset().tool_definitions() {
            let schema = definition.parameters.to_string();
            assert!(
                !schema.contains(r#""$ref":"#),
                "{}",
                definition.name.as_str()
            );
        }
    }

    #[tokio::test]
    async fn sfx_is_per_run_and_cannot_replace_existing_layers() -> anyhow::Result<()> {
        let (_dir, tools) = open();
        let page = add_page(&tools, 500, 500);
        let args = |target| RunArgs {
            target,
            stages: BTreeSet::from([Stage::Detect]),
            sfx: Some(true),
        };
        let before = tools.pipeline.config();
        let run = args(Target::Project).request(&tools)?.config.unwrap();
        assert!(run.detector.onomatopoeia && run.detector.unmarked_only);
        assert_eq!(tools.pipeline.config(), before);
        let mut cx = tools.tool_context();
        let layer = json!({"kind":"block","source":{"content":"existing"}});
        let op = json!({"op":"add_layer","page":page,"index":0,"layer":layer});
        let args_edit = serde_json::from_value(json!({"label":"test","ops":[op]}))?;
        Edit.call(&mut cx, args_edit).await?;
        assert!(args(Target::Project).request(&tools).is_err());
        assert!(args(Target::Pages(vec![page])).request(&tools).is_err());
        let blank = add_page(&tools, 500, 500);
        assert!(args(Target::Pages(vec![blank])).request(&tools).is_ok());
        assert!(
            RunArgs {
                stages: BTreeSet::from([Stage::Recognize]),
                ..args(Target::Project)
            }
            .request(&tools)
            .is_err()
        );
        Ok(())
    }

    #[tokio::test]
    async fn proofreading_only_applies_approved_changes_that_fit_as_one_step() -> anyhow::Result<()>
    {
        use rig_core::test_utils::{MockCompletionModel, MockTurn};
        let (_dir, tools) = open();
        let page = add_page(&tools, 500, 500);
        let mut cx = tools.tool_context();
        let ops: Vec<_> = [
            ("El gato", "The dog", 350),
            ("Hola amigo", "Here is a very long greeting that cannot possibly fit", 100),
            ("12 gatos", "12 dogs", 300),
            ("El gato", "The dog", 350),
            ("El gato", "The dog", 110),
            ("Un gato", "One dog", 300),
            ("Mi gato", "My dog", 300),
        ].into_iter().enumerate().map(|(index, (source, translation, width))| {
            json!({"op":"add_layer", "page":page, "index":index, "layer":{
                "kind":"block", "source":{"content":source},
                "translation":{
                    "content":translation, "language":"en", "style":{"chars":{"size":18.0}},
                    "frame":{"box":{"bounds":{"x":30.0,"y":30.0,"width":width,"height":38.0},"fit":"none"}}
                }
            }})
        }).collect();
        Edit.call(
            &mut cx,
            serde_json::from_value(json!({"label":"test","ops":ops}))?,
        )
        .await?;
        let old = tools.session.lock().revision();
        let mock = MockCompletionModel::from_turns([
            MockTurn::text(
                json!({"changes":[
                    {"number":1,"replace":"dog","with":"cat"},
                    {"number":2,"replace":"","with":"Hello"},
                    {"number":3,"replace":"12 dogs","with":"13 cats"},
                    {"number":4,"replace":"dog","with":"cat"},
                    {"number":5,"replace":"dog","with":"supercalifragilisticexpialidociouscat"},
                    {"number":6,"replace":"missing phrase","with":"cat"},
                    {"number":7,"replace":"dog","with":"cat"},
                    {"number":7,"replace":"dog","with":"fish"}
                ]})
                .to_string(),
            ),
            // Even approval cannot override the checks on 3, 5, 6 and 7.
            MockTurn::text(json!({"approved":[1,1,2,3,5,6,7]}).to_string()),
        ]);
        let review = crate::proofread::Proofread(mock.clone().erase());
        let result = review
            .call(
                &mut cx,
                serde_json::from_value(json!({"page":page,"mode":"both"}))?,
            )
            .await?;
        assert_eq!(mock.requests().len(), 2);
        assert_eq!(result["rejected"], json!([3, 4, 5, 6, 7]));
        assert_eq!(result["applied"].as_array().unwrap().len(), 2, "{result}");
        let project = tools.session.lock().project();
        let texts = project
            .story(page)?
            .into_iter()
            .map(|id| match &project.layer(id).unwrap().content {
                koharu_scene::Content::Block(b) => b.translation.as_ref().unwrap().content.text(),
                _ => unreachable!(),
            })
            .collect::<Vec<_>>();
        assert_eq!(
            texts,
            [
                "The cat", "Hello", "12 dogs", "The dog", "The dog", "One dog", "My dog"
            ]
        );
        assert!(tools.renderer.preflight(&project, page)?.is_empty());
        tools.session.lock().undo()?;
        assert_eq!(tools.session.lock().revision(), old);
        Ok(())
    }

    #[tokio::test]
    async fn proofreading_adaptive_keeps_sound_effects_editable_and_reversible()
    -> anyhow::Result<()> {
        use rig_core::test_utils::{MockCompletionModel, MockTurn};
        let (_dir, tools) = open();
        let page = add_page(&tools, 500, 500);
        let mut cx = tools.tool_context();
        let ops: Vec<_> = [(false, 54), (true, 54), (false, 5)].into_iter().enumerate().map(|(index,(locked,width))| {
            json!({"op":"add_layer", "page":page, "index":index, "layer":{
                "kind":"block", "locked":locked,"role":"sfx", "source":{"content":"RING"},
                "translation":{"content":"RINGING","language":"en","style":{"chars":{"size":26},"align":"center"},
                    "frame":{"box":{"bounds":{"x":30.0,"y":30.0,"width":width,"height":255},"anchor":"center","fit":"none"}}}
            }})
        }).collect();
        Edit.call(
            &mut cx,
            serde_json::from_value(json!({"label":"test","ops":ops}))?,
        )
        .await?;
        let before = tools.session.lock().project();
        let mock = MockCompletionModel::from_turns([MockTurn::text("{}")]);
        let tool = crate::proofread::Proofread(mock.clone().erase());
        let args = || serde_json::from_value(json!({"page":page,"mode":"adaptive"}));
        let result = tool.call(&mut cx, args()?).await?;
        assert_eq!(result["applied"].as_array().unwrap().len(), 1, "{result}");
        let after = tools.session.lock().project();
        let ids = after.story(page)?;
        let koharu_scene::Content::Block(b) = &after.layer(ids[0])?.content else {
            unreachable!()
        };
        let text = b.translation.as_ref().unwrap();
        assert_eq!(text.direction, koharu_scene::Direction::Vertical);
        assert_eq!(text.content.text(), "RINGING");
        assert!(tools.renderer.ink_fits(&after, ids[0], text, true)?);
        for &id in &ids[1..] {
            assert_eq!(before.layer(id)?, after.layer(id)?);
        }
        assert_eq!(tool.call(&mut cx, args()?).await?["applied"], json!([]));
        assert!(mock.requests().is_empty());
        tools.session.lock().undo()?;
        assert_eq!(
            tools.session.lock().project().page(page)?,
            before.page(page)?
        );
        Ok(())
    }

    #[tokio::test]
    async fn proofreading_adaptive_reports_a_verified_meaning_change_without_writing_it()
    -> anyhow::Result<()> {
        use rig_core::test_utils::{MockCompletionModel, MockTurn};
        let (_dir, tools) = open();
        let page = add_page(&tools, 500, 500);
        let mut cx = tools.tool_context();
        // Leave room for the negative left bearing of `T` in some system fonts.
        let block = json!({
            "kind":"block", "source":{"content":"La ventana"},
            "translation":{"content":"The door", "language":"en", "style":{"chars":{"size":18}, "align":"center"},
                "frame":{"box":{"bounds":{"x":30,"y":30,"width":240,"height":100},"anchor":"center"}}}
        });
        Edit.call(
            &mut cx,
            serde_json::from_value(json!({"label":"test", "ops":[
                {"op":"add_layer", "page":page, "index":0, "layer":block}
            ]}))?,
        )
        .await?;
        let before = tools.session.lock().revision();
        let mock = MockCompletionModel::from_turns([
            MockTurn::text(
                json!({"changes":[{"number":1,"replace":"door","with":"window"}]}).to_string(),
            ),
            MockTurn::text(json!({"approved":[1]}).to_string()),
        ]);
        let result = crate::proofread::Proofread(mock.erase())
            .call(
                &mut cx,
                serde_json::from_value(json!({"page":page,"mode":"adaptive"}))?,
            )
            .await?;
        assert_eq!(result["suggestions"][0]["new"], "The window", "{result}");
        assert_eq!(result["applied"], json!([]));
        assert_eq!(result["rejected"], json!([]));
        assert_eq!(tools.session.lock().revision(), before);
        Ok(())
    }

    #[tokio::test]
    async fn proofreading_approval_is_specific_to_one_fitting_alternative() -> anyhow::Result<()> {
        use rig_core::test_utils::{MockCompletionModel, MockTurn};
        let (_dir, tools) = open();
        let page = add_page(&tools, 500, 500);
        let mut cx = tools.tool_context();
        Edit.call(&mut cx,serde_json::from_value(json!({"label":"test","ops":[{"op":"add_layer","page":page,"index":0,"layer":{
            "kind":"block","source":{"content":"Hola amigo"},
            "translation":{"content":"A very long greeting that definitely cannot fit inside a single short line of text", "language":"en", "style":{"chars":{"size":18},"align":"center"},
                "frame":{"box":{"bounds":{"x":30.0,"y":30.0,"width":110,"height":39},"fit":"none","anchor":"center"}}}
        }}]}))?).await?;
        let mock=MockCompletionModel::from_turns([
            MockTurn::text(json!({"changes":[{"number":1,"replace":"","with":"Bye"},{"number":1,"replace":"","with":"Hello"},{"number":1,"replace":"","with":"Hello 99"}]}).to_string()),
            MockTurn::text(json!({"approved":[2,2,3]}).to_string()),
        ]);
        let tool = crate::proofread::Proofread(mock.clone().erase());
        let result = tool
            .call(
                &mut cx,
                serde_json::from_value(json!({"page":page,"mode":"adaptive"}))?,
            )
            .await?;
        assert_eq!(result["applied"][0]["new"], "Hello", "{result}");
        assert_eq!(mock.requests().len(), 2);
        Ok(())
    }

    /// They go with every request, and with a layer's types inlined they took
    /// more than a local model's whole context.
    #[test]
    fn the_tools_leave_a_small_context_room() {
        let mut set = Tools::toolset();
        set.add_tool(crate::proofread::Proofread(
            rig_core::test_utils::MockCompletionModel::from_turns([
                rig_core::test_utils::MockTurn::text("{}"),
            ])
            .erase(),
        ));
        let definitions = set.tool_definitions();
        let taken: usize = definitions
            .iter()
            .map(|tool| tool.description.len() + tool.parameters.to_string().len())
            .sum();
        assert!(taken < 32_000, "{taken} characters");
    }

    /// What agents never send is skipped by schemars attributes on `Op`.
    #[test]
    fn edit_offers_the_ops_agents_send() {
        let schema = Edit.parameters().to_string();
        for op in [
            "update_layer",
            "set_rich_text",
            "set_attribute",
            "translation",
        ] {
            assert!(schema.contains(op), "{op}");
        }
        for op in ["add_file", "write_pixels", "\"add_page\""] {
            assert!(!schema.contains(op), "{op}");
        }
    }

    #[tokio::test]
    async fn preflight_reads_only_the_requested_page_without_making_an_edit() {
        let (_dir, tools) = open();
        let page = add_page(&tools, 100, 100);
        let other = add_page(&tools, 100, 100);
        let mut context = tools.tool_context();
        let edit = json!({"label":"test", "ops":[{"op":"add_layer", "page":page, "index":0,
            "layer":{"kind":"block", "source":{"content":"Hello"}}},
            {"op":"add_layer", "page":page, "id":"$mark", "index":1,
            "layer":{"kind":"block", "source":{"content":"..."}}},
            {"op":"set_attribute", "layer":"$mark", "namespace":"koharu", "key":"unchanged", "value":true}]});
        Edit.call(&mut context, serde_json::from_value(edit).unwrap())
            .await
            .unwrap();
        let revision = tools.session.lock().revision();
        for (page, count) in [(None, 2), (Some(page), 2), (Some(other), 0)] {
            let report = Preflight
                .call(&mut context, PreflightArgs { page, offset: 0 })
                .await
                .unwrap();
            assert_eq!(report["total"], count);
            assert_eq!(report["warnings"], if count == 0 { 0 } else { 1 });
            assert_eq!(report["revision"], json!(revision));
        }
        assert_eq!(tools.session.lock().revision(), revision);
    }

    #[tokio::test]
    async fn a_page_is_read_without_the_paths_its_layers_are_read_with() {
        let (_dir, tools) = open();
        let page = add_page(&tools, 100, 100);
        let block = json!({"kind": "block", "source": {
            "content": [{"insert": "a", "attributes": {"stroke_width": 8.0}}],
        }});
        let ops = json!([
            {"op": "add_layer", "id": "$balloon", "page": page, "index": 0,
             "layer": {"kind": "balloon", "outline": "M10 20 H50 V40 H10 Z"}},
            {"op": "add_layer", "page": page, "parent": "$balloon", "index": 0, "layer": block},
        ]);
        let change = tools
            .session
            .lock()
            .apply(koharu_scene::Edit {
                label: "test".to_owned(),
                ops: serde_json::from_value(ops).expect("ops"),
            })
            .expect("a balloon and its block");
        let Some(Created::Layer { id: layer, .. }) = change.created.first() else {
            panic!("{change:?}");
        };

        let mut context = tools.tool_context();
        let read = GetPage
            .call(&mut context, PageArgs { page })
            .await
            .expect("the page");
        let balloon = &read["layers"][0];
        let bounds = json!({"x": 10.0, "y": 20.0, "width": 40.0, "height": 20.0});
        assert_eq!(balloon["bounds"], bounds);
        assert!(balloon.get("outline").is_none(), "{balloon}");
        let inside = &balloon["children"][0];
        assert!(inside.get("attributes").is_none(), "{inside}");
        // A span's marks share their name with a layer's attributes.
        let marks = &inside["source"]["content"][0]["attributes"];
        assert_eq!(*marks, json!({"stroke_width": 8.0}));

        let whole = GetLayer
            .call(&mut context, LayerArgs { layer: *layer })
            .await
            .expect("the balloon");
        assert_eq!(whole["outline"], "M10 20 H50 V40 H10 Z");
        assert_eq!(whole["children"][0], *inside);
    }

    #[tokio::test]
    async fn rich_text_is_written_as_the_schema_offers_it_and_read_back() {
        let (_dir, tools) = open();
        let page = add_page(&tools, 100, 100);
        let spans = json!([
            {"insert": "The "},
            {"insert": "Holy Sword", "ruby": "Excalibur", "attributes": {"weight": 700}},
            {"insert": " rises"},
        ]);
        let args = json!({"label": "Letter", "ops": [
            {"op": "add_layer", "id": "$block", "page": page, "index": 0,
             "layer": {"kind": "block", "source": {}}},
            {"op": "set_rich_text", "layer": "$block", "spans": spans},
        ]});
        assert_eq!(refusal(&Edit.parameters(), &args), None);
        let mut context = tools.tool_context();
        Edit.call(&mut context, serde_json::from_value(args).expect("an edit"))
            .await
            .expect("the block is lettered");
        let read = GetPage
            .call(&mut context, PageArgs { page })
            .await
            .expect("the page");
        let content = &read["layers"][0]["translation"]["content"];
        assert_eq!(*content, spans, "{read}");
    }

    #[tokio::test]
    async fn an_edit_is_one_undo_step_under_its_label() {
        let (_dir, tools) = open();
        let page = add_page(&tools, 100, 100);
        let before = tools.session.lock().history().steps.len();
        let layer =
            json!({"op": "add_layer", "page": page, "index": 0, "layer": {"kind": "raster"}});
        let args = json!({"label": "Add rasters", "ops": [layer, layer]});
        Edit.call(
            &mut tools.tool_context(),
            serde_json::from_value(args).expect("an edit"),
        )
        .await
        .expect("the layers are added");
        let history = tools.session.lock().history();
        assert_eq!(history.steps.len(), before + 1);
        assert_eq!(
            history.steps.last().map(String::as_str),
            Some("Add rasters")
        );
    }

    #[tokio::test]
    async fn a_run_is_waited_for_to_its_end() {
        // The project has no pages, so detection loads no model.
        let (_dir, tools) = open();
        let args = json!({"target": "project", "stages": ["detect"]});
        let started = Run
            .call(
                &mut tools.tool_context(),
                serde_json::from_value(args).expect("a run"),
            )
            .await
            .expect("the run starts");
        let run = RunId(started.parse().expect("the run's id"));
        let events = Wait
            .call(&mut tools.tool_context(), WaitArgs { run })
            .await
            .expect("the run's events");
        assert_eq!(
            events.last().map(|event| json!(event)),
            Some(json!({"kind": "ended", "run": run, "outcome": {"kind": "done"}}))
        );
    }

    async fn view(tools: &Tools, args: Value) -> Result<DynamicImage, ToolExecutionError> {
        let args = serde_json::from_value(args).expect("a view's arguments");
        let view = View.call(&mut tools.tool_context(), args).await?;
        let ToolResultContent::Image(image) = view else {
            panic!("{view:?}");
        };
        assert_eq!(image.media_type, Some(ImageMediaType::JPEG));
        let DocumentSourceKind::Base64(data) = &image.data else {
            panic!("{:?}", image.data);
        };
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(data)
            .expect("base 64");
        Ok(image::load_from_memory(&bytes).expect("a JPEG"))
    }

    #[tokio::test]
    async fn a_page_view_fits_in_1280_pixels() {
        let (_dir, tools) = open();
        let page = add_page(&tools, 2000, 3000);
        let view = view(&tools, json!({"page": page})).await.expect("a view");
        assert_eq!(view.width().max(view.height()), 1280);
    }

    /// A block's source is read off the scan, whatever was drawn over it
    /// since.
    #[tokio::test]
    async fn a_view_shows_a_region_of_the_scan_under_the_layers() {
        // Under a red layer, a scan whose left half is green and right blue.
        let (_dir, tools) = open();
        let page = add_page(&tools, 200, 100);
        let region = json!({"x": 100, "y": 20, "width": 60, "height": 120});
        let original = json!({"page": page, "original": true, "region": region});
        let error = view(&tools, original.clone()).await.expect_err("no scan");
        assert_eq!(error.message(), "the page has no scan");
        let scan = image::RgbImage::from_fn(200, 100, |x, _| match x < 100 {
            true => Rgb([0, 255, 0]),
            false => Rgb([0, 0, 255]),
        });
        let mut bytes = Vec::new();
        scan.write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
            .expect("a PNG");
        let background = Background {
            file: Hash::of(&bytes),
            visible: true,
            region: None,
        };
        let layer = json!({"op": "add_layer", "page": page, "index": 0, "layer": {
            "kind": "shape", "path": "M0 0 H200 V100 H0 Z", "fill": [1.0, 0.0, 0.0, 1.0],
        }});
        let ops = vec![
            Op::AddFile { bytes },
            Op::SetBackground {
                page: Ref::from(page),
                background: Some(background),
            },
            serde_json::from_value(layer).expect("an op"),
        ];
        tools
            .session
            .lock()
            .apply(koharu_scene::Edit {
                label: "test".to_owned(),
                ops,
            })
            .expect("a scan under a layer");
        // The middle's strongest channel, as a JPEG keeps it.
        let strongest = |view: &DynamicImage| {
            let pixel = view
                .to_rgb8()
                .get_pixel(view.width() / 2, view.height() / 2)
                .0;
            (0..3).max_by_key(|&channel| pixel[channel])
        };
        let scan = view(&tools, original).await.expect("a view");
        // 60 by the 80 of its 120 the page has.
        assert_eq!((scan.width(), scan.height()), (960, 1280));
        assert_eq!(strongest(&scan), Some(2));
        let drawn = view(&tools, json!({"page": page, "region": region}))
            .await
            .expect("a view");
        assert_eq!(strongest(&drawn), Some(0));
        let outside = json!({"x": 200.5, "y": 0, "width": 10, "height": 10});
        let error = view(&tools, json!({"page": page, "region": outside}))
            .await
            .expect_err("outside");
        assert_eq!(error.message(), "the region is outside the page");
    }
}
