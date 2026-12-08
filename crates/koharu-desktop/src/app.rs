//! The app's state: the projects folder, the open projects, each a tab, and
//! what runs on each, the renderer and the pipeline, and the window. The
//! canvas, the interface, the agent, and MCP work on the project in front,
//! as on the document whose tab is in front in Photoshop and Clip Studio
//! Paint. Each open project's session tells every change, whichever writer
//! made it, and the app shows and tells those of the one in front.

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};

use anyhow::{Context as _, Result, ensure};
use futures::StreamExt as _;
use koharu_agent::{Agent, McpServer, Tools};
use koharu_canvas::{Canvas, Effect, Facing, Side, Snapshot};
use koharu_pipeline::{Area, Pipeline, PipelineConfig, Request, RunId, Stage, Target};
use koharu_renderer::Renderer;
use koharu_scene::{Change, EXTENSION, Edit, PageId, ProjectId, Session};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager as _};
use tauri_runtime_cef::CefRuntime;
use tokio::sync::broadcast::{Receiver, error::RecvError};
use tokio_util::task::AbortOnDropHandle;

use crate::{
    commands::{agent, import},
    events::{self, Event},
    library::Library,
    screen::{self, Screen},
};

pub struct App {
    pub library: Library,
    pub renderer: Renderer,
    pub pipeline: Pipeline,
    pub screen: Screen,
    pub projects: Mutex<Projects>,
    /// Held while it opens what the system asked, one request at a time.
    opening: Mutex<()>,
    turning: Mutex<()>,
    /// Set once the window's app starts, before anything is told.
    handle: OnceLock<AppHandle<CefRuntime>>,
    /// Set once it listens; serves the project in front.
    mcp: OnceLock<McpServer>,
    /// Kept from first use, as X11 serves copied text from the handle that
    /// copied it, and that text goes with the handle unless a clipboard
    /// manager takes it.
    clipboard: Mutex<Option<arboard::Clipboard>>,
}

/// The page facing the shown one in a two-page spread, and its side.
#[derive(Clone, Copy, Debug, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FacingPage {
    pub page: PageId,
    pub side: Side,
}

/// What the canvas shows of the project in front: its session, its page,
/// and the page facing that one in a spread.
type Shown = (Arc<Mutex<Session>>, Option<PageId>, Option<FacingPage>);

#[derive(Clone, Serialize, specta::Type)]
pub struct Tab {
    pub id: ProjectId,
    pub name: String,
}

/// The open projects' tabs, in order, and the one in front.
#[derive(Clone, Serialize, specta::Type)]
pub struct Tabs {
    pub open: Vec<Tab>,
    pub front: Option<ProjectId>,
}

/// The open projects, in their tabs' order, and the one in front, which is
/// one of them while any is open.
#[derive(Default)]
pub struct Projects {
    open: Vec<Project>,
    front: Option<ProjectId>,
}

impl Projects {
    pub fn front(&self) -> Option<&Project> {
        self.open
            .iter()
            .find(|project| Some(project.id) == self.front)
    }

    pub fn front_mut(&mut self) -> Option<&mut Project> {
        let front = self.front;
        self.open
            .iter_mut()
            .find(|project| Some(project.id) == front)
    }

    /// The open project `id`, in front or not, as what runs on one finds
    /// it after its tab went behind another.
    pub fn get_mut(&mut self, id: ProjectId) -> Option<&mut Project> {
        self.open.iter_mut().find(|project| project.id == id)
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Project> {
        self.open.iter_mut()
    }

    pub fn at(&self, path: &Path) -> Option<ProjectId> {
        self.open
            .iter()
            .find(|project| project.session.lock().path() == path)
            .map(|project| project.id)
    }

    fn tabs(&self) -> Tabs {
        Tabs {
            open: self
                .open
                .iter()
                .map(|project| Tab {
                    id: project.id,
                    name: project.name.clone(),
                })
                .collect(),
            front: self.front,
        }
    }
}

/// An open project, and what runs on it, which go when it closes.
pub struct Project {
    pub id: ProjectId,
    /// Its file's name, without the extension.
    pub name: String,
    pub session: Arc<Mutex<Session>>,
    /// The page the canvas shows; `None` when the project has none.
    pub page: Option<PageId>,
    /// The page facing it, while the reader shows a two-page spread.
    pub facing: Option<FacingPage>,
    /// The conversation with the agent, on the model it was made with.
    pub conversation: Option<(String, Arc<tokio::sync::Mutex<Agent>>)>,
    /// The agent's run going on, numbered, which closing aborts.
    pub run: Option<(u64, AbortOnDropHandle<()>)>,
    /// An extension's chapter loading into it, which closing stops.
    pub loading: Option<AbortOnDropHandle<()>>,
    canvas: Option<Canvas>,
    /// Shows and tells the session's changes.
    _relay: AbortOnDropHandle<()>,
}

impl App {
    pub fn new(library: Library, renderer: Renderer, pipeline: Pipeline) -> Self {
        Self {
            library,
            renderer,
            screen: Screen::default(),
            pipeline,
            projects: Mutex::default(),
            opening: Mutex::new(()),
            turning: Mutex::new(()),
            handle: OnceLock::new(),
            mcp: OnceLock::new(),
            clipboard: Mutex::new(None),
        }
    }

    /// Uses the clipboard, made on first use.
    fn clipboard<T>(
        &self,
        f: impl FnOnce(&mut arboard::Clipboard) -> Result<T, arboard::Error>,
    ) -> Result<T, arboard::Error> {
        let mut clipboard = self.clipboard.lock();
        let clipboard = match &mut *clipboard {
            Some(clipboard) => clipboard,
            none => none.insert(arboard::Clipboard::new()?),
        };
        f(clipboard)
    }

    /// Lets the clipboard go as Koharu quits, as X11 then hands its copied
    /// text to a clipboard manager. The app itself is never dropped: it
    /// holds the window's app, which holds it.
    pub fn let_go_of_clipboard(&self) {
        self.clipboard.lock().take();
    }

    /// Starts telling the interface every run's events and every download,
    /// and serving MCP.
    pub fn start(self: &Arc<Self>, handle: AppHandle<CefRuntime>) {
        let _ = self.handle.set(handle);
        let app = Arc::clone(self);
        let mut runs = self.pipeline.events();
        tauri::async_runtime::spawn(async move {
            loop {
                match runs.recv().await {
                    Ok(event) => app.emit(events::PIPELINE, event),
                    Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return,
                }
            }
        });
        let app = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            let mut transfers = koharu_runtime::transfers();
            while let Some(transfer) = transfers.next().await {
                app.emit(events::DOWNLOAD, transfer);
            }
        });
        let app = Arc::clone(self);
        tauri::async_runtime::spawn(async move {
            // The `serve` example's port, fixed so a client's configuration
            // stays valid from one launch to the next.
            match McpServer::start(7878, agent::toolset()).await {
                Ok(server) => {
                    let server = app.mcp.get_or_init(|| server);
                    let projects = app.projects.lock();
                    server.open(projects.front().map(|project| app.tools(project)));
                }
                Err(error) => {
                    tracing::warn!("couldn't serve MCP on port 7878: {error:#}");
                }
            }
        });
    }

    /// Tells the interface `payload`, once it can be told.
    pub fn emit<T: Serialize + Clone>(&self, event: Event<T>, payload: T) {
        if let Some(handle) = self.handle.get() {
            event.tell(handle, payload);
        }
    }

    /// Opens `files`, which the system asked Koharu to open with a
    /// double-click or Open With: each project file where it is, in a tab,
    /// the last in front, as Photoshop opens documents; the rest into the
    /// project in front, or the one named after the first. One request at a
    /// time, so pages asked for together go into one project. A failure is
    /// only logged: no command asked.
    pub fn opened(self: &Arc<Self>, files: impl IntoIterator<Item = PathBuf>) {
        let (projects, pages): (Vec<_>, Vec<_>) = files.into_iter().partition(|file| {
            file.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION))
        });
        let app = Arc::clone(self);
        tauri::async_runtime::spawn_blocking(move || {
            let _one_at_a_time = app.opening.lock();
            let open = || -> Result<()> {
                for path in &projects {
                    app.open(path)?;
                }
                if let Some(first) = pages.first() {
                    if app.projects.lock().front().is_none() {
                        let name = first.file_stem().unwrap_or_default();
                        app.open_or_create(&name.to_string_lossy())?;
                    }
                    import::from_paths(&*app.session()?, pages)?;
                }
                Ok(())
            };
            if let Err(error) = open() {
                tracing::warn!("couldn't open what the system asked: {error:#}");
            }
        });
    }

    /// Brings the window forward, for Koharu launched again while it runs.
    pub fn bring_forward(&self) {
        if let Some(window) = self
            .handle
            .get()
            .and_then(|handle| handle.get_window(screen::MAIN))
        {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }

    /// Opens the project file at `path` in a new tab, in front, or brings
    /// its tab forward when it's open: a project's file is held by the one
    /// session that has it open.
    pub fn open(self: &Arc<Self>, path: &Path) -> Result<ProjectId> {
        let _one_at_a_time = self.turning.lock();
        let open = self.projects.lock().at(path);
        match open {
            Some(id) => self.turn(Some(id)).map(|()| id),
            None => self.add(self.library.load(path)?),
        }
    }

    pub fn open_or_create(self: &Arc<Self>, name: &str) -> Result<ProjectId> {
        let path = self.library.path(name)?;
        if path.exists() {
            return self.open(&path);
        }
        self.create(name)
    }

    pub fn create(self: &Arc<Self>, name: &str) -> Result<ProjectId> {
        let _one_at_a_time = self.turning.lock();
        self.add(self.library.create(name)?)
    }

    /// Opens `session` in a new tab after the others, in front, at its
    /// first page, under the turning lock.
    fn add(self: &Arc<Self>, session: Session) -> Result<ProjectId> {
        let id = session.id();
        let name = session
            .path()
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let page = session.project().pages().next().map(|page| page.id);
        let relay = self.relay(id, session.subscribe());
        {
            let mut projects = self.projects.lock();
            // A copy of a project's file holds the project's id, which its
            // tab and the pipeline know it by.
            ensure!(
                projects.open.iter().all(|project| project.id != id),
                "a copy of {name:?} is already open"
            );
            projects.open.push(Project {
                id,
                name,
                session: Arc::new(Mutex::new(session)),
                page,
                facing: None,
                conversation: None,
                run: None,
                loading: None,
                canvas: None,
                _relay: relay,
            });
        }
        self.turn(Some(id)).map(|()| id)
    }

    pub fn bring(self: &Arc<Self>, id: ProjectId) -> Result<()> {
        let _one_at_a_time = self.turning.lock();
        self.turn(Some(id))
    }

    /// Closes the open project `id` and stops what runs on it, so nothing
    /// writes to a closed session. The tab after it comes forward in its
    /// place, or the one before the last, as a browser's does.
    pub fn close(self: &Arc<Self>, id: ProjectId) -> Result<()> {
        let _one_at_a_time = self.turning.lock();
        let next = {
            let projects = self.projects.lock();
            let Some(at) = projects.open.iter().position(|project| project.id == id) else {
                return Ok(());
            };
            (projects.front == Some(id)).then(|| {
                let beside = projects
                    .open
                    .get(at + 1)
                    .or(at.checked_sub(1).map(|at| &projects.open[at]));
                beside.map(|project| project.id)
            })
        };
        // Its typing commits as it leaves the front, before it closes.
        let turned = next.map_or(Ok(()), |next| self.turn(next));
        let tabs = {
            let mut projects = self.projects.lock();
            projects.open.retain(|project| project.id != id);
            projects.tabs()
        };
        self.pipeline.close(id);
        self.emit(events::PROJECTS, tabs);
        turned
    }

    pub fn tabs(&self) -> Tabs {
        self.projects.lock().tabs()
    }

    /// Puts the open project `to` in front, or none: the canvas of the one
    /// in front leaves the window with it, its typing committed, and `to`'s
    /// takes its place, showing its page as it is now. Under the turning
    /// lock, and never on the main thread, which it waits for.
    fn turn(self: &Arc<Self>, to: Option<ProjectId>) -> Result<()> {
        {
            let projects = self.projects.lock();
            if projects.front == to {
                return Ok(());
            }
            ensure!(
                to.is_none_or(|to| projects.open.iter().any(|project| project.id == to)),
                "the project isn't open"
            );
        }
        // Whatever the canvas answered before this is carried out by now,
        // on the project still in front. Before the window opens, as in
        // tests, there's no canvas to take.
        let behind = self
            .screen
            .take_canvas(Arc::clone(self))
            .blocking_recv()
            .ok()
            .flatten();
        let (canvas, tabs, page) = {
            let mut projects = self.projects.lock();
            if let Some(project) = projects.front_mut() {
                project.canvas = behind;
            }
            projects.front = to;
            let tabs = projects.tabs();
            let front = projects.front_mut().map(|project| {
                let canvas = project.canvas.take().unwrap_or_else(|| {
                    Canvas::new(Arc::clone(&project.session), self.renderer.clone())
                });
                (canvas, project.page)
            });
            if let Some(server) = self.mcp.get() {
                server.open(projects.front().map(|project| self.tools(project)));
            }
            let (canvas, page) = front.unzip();
            (canvas, tabs, page.flatten())
        };
        self.screen.set_canvas(canvas);
        self.emit(events::PROJECTS, tabs);
        self.emit(events::PAGE, page);
        self.redraw()
    }

    /// The session of the project in front.
    pub fn session(&self) -> Result<Arc<Mutex<Session>>> {
        self.projects
            .lock()
            .front()
            .map(|project| Arc::clone(&project.session))
            .context("no project is open")
    }

    /// The agent's tools on `project`.
    pub fn tools(&self, project: &Project) -> Tools {
        Tools::new(
            Arc::clone(&project.session),
            self.pipeline.clone(),
            self.renderer.clone(),
        )
    }

    /// Runs `stages` on `target` in the project in front, with `config` in the
    /// pipeline's settings' place when given. The pipeline traces the run
    /// under whatever asked for it.
    pub fn process(
        &self,
        target: Target,
        stages: BTreeSet<Stage>,
        config: Option<PipelineConfig>,
    ) -> Result<RunId> {
        Ok(self.pipeline.run(
            self.session()?,
            Request {
                target,
                stages,
                config,
            },
        )?)
    }

    /// Runs `edit` on the project in front as one undo step.
    pub fn edit(&self, edit: Edit) -> Result<Change> {
        tracing::info!(label = %edit.label, ops = edit.ops.len(), "edit");
        Ok(self.session()?.lock().apply(edit)?)
    }

    /// Tells the interface the changes of the project `id`'s session while
    /// it's in front, and shows them on the canvas one redraw at a time: a
    /// burst, and what comes during a redraw, shows once. The shown page
    /// settles before the interface hears of a change, as it reads the
    /// shown page again for one: a page the change removed would otherwise
    /// be the one it asks for. Behind another project its changes go
    /// untold: the interface reads it again when it comes forward.
    fn relay(
        self: &Arc<Self>,
        id: ProjectId,
        mut changes: Receiver<Change>,
    ) -> AbortOnDropHandle<()> {
        let app = Arc::clone(self);
        AbortOnDropHandle::new(tokio::spawn(async move {
            loop {
                let mut told = Vec::new();
                let lagged = match changes.recv().await {
                    Ok(change) => {
                        told.push(change);
                        false
                    }
                    Err(RecvError::Lagged(_)) => true,
                    Err(RecvError::Closed) => return,
                };
                while let Ok(change) = changes.try_recv() {
                    told.push(change);
                }
                let showing = Arc::clone(&app);
                let shown = tokio::task::spawn_blocking(move || {
                    // Its page reaches the window before another project's
                    // canvas can take its canvas's place there.
                    let _in_front = showing.turning.lock();
                    if showing.projects.lock().front != Some(id) {
                        return Ok(());
                    }
                    let shown = showing.settle();
                    // The interface missed changes: told the same tabs
                    // again, it reads the project again.
                    if lagged {
                        showing.emit(events::PROJECTS, showing.tabs());
                    }
                    for change in told {
                        showing.emit(events::CHANGE, change);
                    }
                    shown.map_or(Ok(()), |shown| showing.show(shown))
                })
                .await;
                if let Err(error) = shown.map_err(anyhow::Error::from).and_then(|result| result) {
                    tracing::error!("failed to show the project: {error:#}");
                }
            }
        }))
    }

    /// Shows the page of the project in front as it is now. A page that
    /// went away gives its place to the first. No project comes forward
    /// meanwhile, so the page reaches its own project's canvas; never on the
    /// main thread, which a project coming forward waits for.
    pub fn refresh(self: &Arc<Self>) -> Result<()> {
        let _in_front = self.turning.lock();
        self.redraw()
    }

    /// `refresh`, under the turning lock.
    fn redraw(self: &Arc<Self>) -> Result<()> {
        self.settle().map_or(Ok(()), |shown| self.show(shown))
    }

    /// The session of the project in front and the page it shows, which
    /// moves to the first when it went away, telling the interface so; a
    /// facing page that went away leaves the page on its own.
    fn settle(&self) -> Option<Shown> {
        let (session, page, facing, moved) = {
            let mut projects = self.projects.lock();
            let project = projects.front_mut()?;
            let pages = project.session.lock().project();
            let moved = project.page.is_none_or(|page| pages.page(page).is_err());
            if moved {
                project.page = pages.pages().next().map(|page| page.id);
            }
            if moved
                || project
                    .facing
                    .is_some_and(|facing| pages.page(facing.page).is_err())
            {
                project.facing = None;
            }
            (
                Arc::clone(&project.session),
                project.page,
                project.facing,
                moved,
            )
        };
        if moved {
            self.emit(events::PAGE, page);
        }
        Some((session, page, facing))
    }

    /// Shows `page` of `session` on the canvas, with the page facing it, or
    /// an empty canvas when the project has no page.
    fn show(&self, (session, page, facing): Shown) -> Result<()> {
        match page {
            Some(page) => {
                let facing = facing
                    .map(|facing| {
                        anyhow::Ok(Facing {
                            snapshot: self.render(&session, facing.page)?,
                            side: facing.side,
                        })
                    })
                    .transpose()?;
                self.screen.show(self.render(&session, page)?, facing);
            }
            None => self
                .screen
                .set_canvas(Some(Canvas::new(session, self.renderer.clone()))),
        }
        Ok(())
    }

    /// `page` as `session` holds it now. The snapshot reads the project the
    /// frame drew, under the same lock, so the canvas never takes it.
    fn render(&self, session: &Mutex<Session>, page: PageId) -> Result<Snapshot> {
        let session = session.lock();
        let frame = self.renderer.render(&session, page)?;
        Snapshot::new(frame, &session).context("the page is gone")
    }

    /// Carries out what a canvas gesture did, and gives back the page as its
    /// edits left it, so the redraw that ends the gesture shows them: the
    /// relay renders a change only later, on another thread, and the canvas
    /// would meanwhile draw the page from before the edit.
    pub fn handle(self: &Arc<Self>, effects: Vec<Effect>) -> Option<Snapshot> {
        let mut edited = false;
        for effect in effects {
            let result = match effect {
                Effect::Edit(edit) => self.edit(edit).map(|_| edited = true),
                Effect::Selection(layers) => {
                    tracing::info!(layers = layers.len(), "selection");
                    self.emit(events::SELECTION, layers);
                    Ok(())
                }
                // The screen tells the camera itself, the view's turn with it.
                Effect::Camera(_) | Effect::Turn(_) => Ok(()),
                Effect::Color(color) => {
                    tracing::info!(?color, "color picked");
                    self.emit(events::COLOR, color);
                    Ok(())
                }
                Effect::BrushDiameter(diameter) => {
                    self.emit(events::BRUSH_DIAMETER, diameter);
                    Ok(())
                }
                Effect::Tool(tool) => {
                    tracing::info!(?tool, "tool picked");
                    self.emit(events::TOOL, tool);
                    Ok(())
                }
                Effect::Notice(notice) => {
                    tracing::info!(?notice, "canvas notice");
                    self.emit(events::NOTICE, notice);
                    Ok(())
                }
                Effect::Copy(text) => self
                    .clipboard(|clipboard| clipboard.set_text(text))
                    .context("the clipboard took no text"),
                // Windows' clipboard ends lines with CR LF; text breaks
                // lines with LF.
                Effect::Paste => self
                    .clipboard(|clipboard| clipboard.get_text())
                    .map(|text| self.screen.insert(text.replace("\r\n", "\n")))
                    .context("the clipboard has no text"),
                Effect::Inpaint {
                    page,
                    layer,
                    rect,
                    mask,
                } => self
                    .process(
                        Target::Area {
                            page,
                            area: Area { rect, pixels: mask },
                            prompt: None,
                            layer: Some(layer),
                        },
                        BTreeSet::from([Stage::Inpaint]),
                        None,
                    )
                    .map(drop),
            };
            if let Err(error) = result {
                tracing::error!("failed to carry out a canvas gesture: {error:#}");
            }
        }
        if !edited {
            return None;
        }
        let (session, page) = {
            let projects = self.projects.lock();
            let project = projects.front()?;
            (Arc::clone(&project.session), project.page?)
        };
        self.render(&session, page)
            .inspect_err(|error| tracing::error!("failed to show a canvas edit: {error:#}"))
            .ok()
    }
}
