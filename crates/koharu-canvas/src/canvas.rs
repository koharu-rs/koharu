//! The canvas: it owns the view, what's shown, the selection, the tool's
//! settings, and the gesture in progress. It routes each pointer event to
//! the tool or the gesture, applies what they answer about its own state,
//! and draws.

use std::{
    cell::RefCell,
    collections::{HashMap, hash_map::Entry},
    sync::Arc,
    time::Instant,
};

use anyhow::Context as _;
use cursor_icon::CursorIcon;
use image::RgbaImage;
use koharu_renderer::{Drawing, Gpu, Label, Renderer};
use koharu_scene::{CharStyle, Content, Layer, LayerId, PageId, Projection, Rgba, Session, Text};
use kurbo::{Affine, Point, Rect, Shape as _, Size, TranslateScale, Vec2};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use ui_events::keyboard::{Code, Key, KeyState, KeyboardEvent, Modifiers, NamedKey};
use ui_events::pointer::{
    PointerButton, PointerButtonEvent, PointerEvent, PointerGesture, PointerGestureEvent,
    PointerInfo, PointerScrollEvent, PointerType, PointerUpdate,
};
use vello_gpu::peniko::Color;

use crate::{
    Brush, Camera, Colors, Effect, Grid, Stamp, Story, Tool, Wand,
    area::{Area, Mode},
    control::{Control, REACH},
    draw::{Target, color, overlay::Overlay},
    gesture::{Context, Gesture, GestureLook, Press},
    selection::Selection,
    snapshot::{Part, Snapshot},
    tools::{
        self,
        brush::{Source, coverage},
        pan::{Pan, Turn},
        text::Draft,
    },
    typing::{Drag, Keyed, RubyEdit, Typed, Typing},
    view::{Sample, View},
};

/// How near a press, in device-independent pixels, still lands on the text
/// being typed.
const TYPING_SLACK: f64 = 4.0;

/// How far past `TYPING_SLACK`, in device-independent pixels, a press moves
/// the text being typed, as Photoshop's Type tool does just outside its text.
const TYPING_MOVE: f64 = 8.0;

/// A page shown beside the canvas's own in a two-page spread, as a book's
/// facing pages are, on its `side`. A spread is only read: while one shows,
/// the canvas takes no input and draws no overlay, so its pages' places
/// never meet the tools.
pub struct Facing {
    pub snapshot: Snapshot,
    pub side: Side,
}

/// Which side of the canvas's own page a facing page is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, specta::Type)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Left,
    Right,
}

/// The page viewport over one open project. It reads the project, never
/// writes it: every change leaves as an `Effect::Edit` for the host.
pub struct Canvas {
    session: Arc<Mutex<Session>>,
    /// Lays out the text being typed, as the host's renders lay it out.
    renderer: Renderer,
    view: View,
    colors: Colors,
    snapshot: Option<Snapshot>,
    facing: Option<Facing>,
    tool: Tool,
    brush: Brush,
    wand: Wand,
    stamp: Stamp,
    grid: Grid,
    story: Story,
    original: bool,
    /// Story's numbers laid out, by number and whether it's a sound
    /// effect's, until the colours change.
    numbers: RefCell<HashMap<(usize, bool), Label>>,
    /// The rulers' numbers laid out, by value, until the colours change.
    marks: RefCell<HashMap<i64, Label>>,
    selection: Selection,
    /// What the marquee, the lasso, and the magic wand marked of the page's
    /// pixels, as Photoshop's selection; another page drops it.
    area: Option<Area>,
    /// Where the clone stamp copies from on the page; another page drops it.
    source: Option<Source>,
    /// Bumped whenever the area changes.
    marked: u64,
    gesture: Option<Active>,
    /// The text being typed into, as Photoshop's Type tool types.
    typing: Option<Typing>,
    /// The pointer's last place, while it's over the canvas.
    pointer: Option<Sample>,
    /// The key whose press the canvas took, until it's released.
    held: Option<Code>,
    /// Bumped by every `show`.
    generation: u64,
    target: Option<Target>,
    /// What the last draw showed: a draw that would show the same does
    /// nothing.
    drawn: Option<Look>,
}

/// What a draw shows: everything it reads, compared in one place.
#[derive(Clone, Debug, PartialEq)]
struct Look {
    size: Size,
    /// The camera's, which has no equality of its own.
    translation: Vec2,
    zoom: f64,
    turn: f64,
    /// A count every `show` bumps, not the frame's revision: a frame of
    /// the same revision draws differently once `[renderer]` changes.
    generation: u64,
    /// The layers a gesture lifts out of the page to draw itself.
    lifted: Vec<LayerId>,
    scale: f64,
    /// The rulers' breadth, while they show.
    ruler: Option<f64>,
    colors: Colors,
    tool: Tool,
    brush: Brush,
    grid: Grid,
    story: Story,
    original: bool,
    selection: Vec<LayerId>,
    hover: Option<LayerId>,
    anchors: Vec<usize>,
    /// A count every change of the area bumps.
    area: u64,
    /// Where the pointer is in the viewport, while the brush's ring or the
    /// rulers' markers follow it.
    pointer: Option<Point>,
    gesture: GestureLook,
    /// The typing session's changes, and whether its caret shows.
    typing: Option<(u64, bool)>,
}

/// A gesture, and the pointer and button that own it.
struct Active {
    pointer: u64,
    button: Option<PointerButton>,
    gesture: Gesture,
}

impl Canvas {
    pub fn new(session: Arc<Mutex<Session>>, renderer: Renderer) -> Self {
        Self {
            session,
            renderer,
            view: View::default(),
            colors: Colors::default(),
            snapshot: None,
            facing: None,
            tool: Tool::default(),
            brush: Brush::default(),
            wand: Wand::default(),
            stamp: Stamp::default(),
            grid: Grid::default(),
            story: Story::default(),
            original: false,
            numbers: RefCell::new(HashMap::new()),
            marks: RefCell::new(HashMap::new()),
            selection: Selection::default(),
            area: None,
            source: None,
            marked: 0,
            gesture: None,
            typing: None,
            pointer: None,
            held: None,
            generation: 0,
            target: None,
            drawn: None,
        }
    }

    /// Where the canvas sits in the window, in physical pixels, as pointer
    /// events place the pointer, and how many make a device-independent one.
    pub fn set_viewport(&mut self, viewport: Rect, scale: f64) {
        self.view.set_viewport(viewport, scale);
    }

    /// Shows `snapshot`, of the frame the host rendered after a change. One
    /// of another page fits the camera to it.
    pub fn show(&mut self, snapshot: Snapshot) {
        // The project changed under a gesture, by another writer: it would
        // write over that change, so it's dropped, as the editor's was.
        if self
            .snapshot
            .as_ref()
            .is_some_and(|old| old.frame().revision() != snapshot.frame().revision())
        {
            self.gesture = None;
        }
        let other = self
            .snapshot
            .as_ref()
            .is_none_or(|old| old.page().id != snapshot.page().id);
        // Typing keeps what's typed across another change, such as the type
        // bar's paragraph settings, with the text's frame, place, and style
        // as that change left them; it stops once its text is gone.
        let typed = self.typing.as_ref().map(Typing::target);
        match typed {
            Some(_) if other => self.typing = None,
            Some(Some(layer)) => match typable(&snapshot.page().layers, layer) {
                Some(text) => {
                    if let Some(typing) = &mut self.typing
                        && typing.rebase(snapshot.project(), &text).is_err()
                    {
                        self.typing = None;
                    }
                }
                None => self.typing = None,
            },
            _ => {}
        }
        if other {
            self.deselect();
            self.source = None;
        }
        self.snapshot = Some(snapshot);
        self.generation += 1;
        self.view.set_page(self.page_size(), other);
    }

    /// Shows `facing` beside the page, or no page beside it; another
    /// facing page fits the camera to the spread.
    pub fn face(&mut self, facing: Option<Facing>) {
        let shown = |facing: Option<&Facing>| facing.map(|f| (f.snapshot.page().id, f.side));
        let other = shown(self.facing.as_ref()) != shown(facing.as_ref());
        if facing.is_some() {
            self.gesture = None;
        }
        self.facing = facing;
        self.generation += 1;
        self.view.set_page(self.page_size(), other);
    }

    pub fn set_colors(&mut self, colors: Colors) {
        self.colors = colors;
        self.numbers.get_mut().clear();
        self.marks.get_mut().clear();
    }

    /// Shows or hides the rulers along the viewport's top and left, which
    /// take no press; a fitted page fits what they leave.
    pub fn set_rulers(&mut self, rulers: bool) {
        self.view.set_rulers(rulers);
    }

    /// The grid over the page, and whether a drag snaps to it.
    pub fn set_grid(&mut self, grid: Grid) {
        self.grid = grid;
    }

    /// What the Story panel shows, which the canvas numbers the texts for.
    pub fn set_story(&mut self, story: Story) {
        self.story = story;
    }

    /// Whether the page shows its scan alone, without its layers.
    pub fn set_original(&mut self, original: bool) {
        self.original = original;
    }

    pub fn camera(&self) -> TranslateScale {
        self.view.camera()
    }

    /// Moves the camera, kept so some of the page stays in view.
    pub fn set_camera(&mut self, camera: TranslateScale) {
        self.view.set_camera(camera);
    }

    /// Where the page shows, in device-independent pixels, while the viewport
    /// shows one.
    pub fn placement(&self) -> Option<Camera> {
        self.view.placement()
    }

    /// Zooms about the viewport's centre to `zoom` device-independent pixels
    /// a page pixel.
    pub fn zoom_to(&mut self, zoom: f64) {
        self.view.zoom_to(zoom);
    }

    /// Puts the view upright again, as Photoshop's Reset View does.
    pub fn reset_turn(&mut self) {
        self.view.set_turn(0.0);
    }

    /// Fits the page in the viewport, and keeps it fitted as the viewport
    /// changes until the camera moves.
    pub fn fit(&mut self) -> TranslateScale {
        self.view.fit()
    }

    /// The tool the host picked. A gesture in progress is cancelled, and
    /// typing is committed, as Photoshop commits type on another tool;
    /// returns what that commit does. The tool in use changes nothing, as
    /// the host sets back one the canvas picked.
    pub fn set_tool(&mut self, tool: Tool) -> Vec<Effect> {
        if tool == self.tool {
            return Vec::new();
        }
        self.cancel();
        self.tool = tool;
        self.finish_typing()
    }

    pub fn tool(&self) -> Tool {
        self.tool
    }

    pub fn set_brush(&mut self, brush: Brush) {
        self.brush = brush;
    }

    pub fn set_wand(&mut self, wand: Wand) {
        self.wand = wand;
    }

    pub fn set_stamp(&mut self, stamp: Stamp) {
        self.stamp = stamp;
    }

    /// The selection the host made, such as the Layers panel's. A gesture
    /// in progress is cancelled, and typing into another layer is committed;
    /// returns what that commit does.
    pub fn select(&mut self, layers: Vec<LayerId>) -> Vec<Effect> {
        self.cancel();
        let typed = self.typing.as_ref().map(Typing::target);
        let effects = match typed {
            Some(Some(layer)) if layers == [layer] => Vec::new(),
            Some(_) => self.finish_typing(),
            None => Vec::new(),
        };
        self.selection.set(layers);
        effects
    }

    /// Brings `layer` into view at the zoom it has, when some of it is out
    /// of it, as a search shows what it finds.
    pub fn reveal(&mut self, layer: LayerId) {
        let control = self
            .snapshot
            .as_ref()
            .and_then(|shown| shown.control(layer));
        if let Some(bounds) = control.map(|control| control.outline().bounding_box()) {
            self.view.reveal(bounds);
        }
    }

    pub fn selection(&self) -> &[LayerId] {
        self.selection.ids()
    }

    /// Moves the selection `by` page pixels with the Move tool, as an arrow
    /// key does; nothing with another tool. Returns the edit.
    pub fn nudge(&mut self, by: Vec2) -> Vec<Effect> {
        if self.tool != Tool::Select {
            return Vec::new();
        }
        let effects = self
            .context()
            .map_or_else(Vec::new, |cx| tools::select::nudge(&cx, by));
        self.apply(effects)
    }

    /// Where the selection lies on the page, in page pixels, which the host
    /// places its own controls beside: its layers as they're laid out, a
    /// point text's lines included, and the handles drawn on them as far as
    /// a pointer reaches them, so the host's controls keep off those; `None`
    /// while nothing selected shows. While typing, the text as typed, with a
    /// box's frame and the handles on it.
    pub fn selection_bounds(&self) -> Option<Rect> {
        let reach = self.view.page_length(REACH);
        let reached = |control: &Control| {
            control
                .handles()
                .into_iter()
                .map(|handle| control.handle_point(handle, &self.view))
                .fold(control.outline().bounding_box(), |bounds, point| {
                    bounds.union(Rect::from_center_size(point, (2.0 * reach, 2.0 * reach)))
                })
        };
        if let Some(typing) = &self.typing {
            let text = typing.transform().map_rect(typing.lettering().bounds());
            return typing
                .control()
                .map(|control| reached(&control))
                .into_iter()
                .chain(text)
                .reduce(|all, bounds| all.union(bounds));
        }
        self.snapshot
            .as_ref()?
            .controls()
            .iter()
            .filter(|control| self.selection.contains(control.layer))
            .map(reached)
            .reduce(|all, bounds| all.union(bounds))
    }

    /// The scale fitting draws the selection's text at, 1 at its set size,
    /// for the host to show the size a text fitted to its frame is drawn at:
    /// the text being typed's, or the selected texts' when they share one.
    pub fn fit_scale(&self) -> Option<f64> {
        if let Some(typing) = &self.typing {
            return Some(f64::from(typing.lettering().scale()));
        }
        let frame = self.snapshot.as_ref()?.frame();
        // A block's text is its translation's.
        let mut scales = self.selection.ids().iter().filter_map(|&layer| {
            let text = frame.layer(layer).and_then(|drawn| drawn.text());
            text.or_else(|| frame.translation(layer)?.text())
                .map(|text| text.scale)
        });
        let first = scales.next()?;
        scales
            .all(|scale| scale == first)
            .then_some(f64::from(first))
    }

    /// Where the area the marquee, the lasso, and the magic wand marked lies
    /// on the page, in page pixels, which the host places its fill's controls
    /// beside; `None` while there's none.
    pub fn area_bounds(&self) -> Option<Rect> {
        self.area.as_ref().map(Area::bounds)
    }

    /// The area for the host to fill, as Photoshop's Generative Fill fills a
    /// selection: its page, its bounds, and its coverage over them, a byte a
    /// pixel. The area stays, to fill again.
    pub fn area(&self) -> Option<(PageId, koharu_scene::Rect, Vec<u8>)> {
        let (rect, mask) = self.area.as_ref()?.cropped();
        Some((self.snapshot.as_ref()?.page().id, rect, mask))
    }

    /// Drops the area, as Photoshop's Deselect does.
    pub fn deselect(&mut self) {
        if self.area.take().is_some() {
            self.marked += 1;
        }
    }

    pub fn is_typing(&self) -> bool {
        self.typing.is_some()
    }

    /// The text being typed into, for the host's type bar; `None` when
    /// nothing is.
    pub fn typing(&self) -> Option<Typed> {
        self.typing.as_ref().map(Typing::typed)
    }

    /// Styles what's selected while typing with `patch`'s values, or holds
    /// them for what's typed next at a caret.
    pub fn style_typing(&mut self, patch: &CharStyle) -> anyhow::Result<()> {
        match &mut self.typing {
            Some(typing) => typing.style(patch),
            None => Ok(()),
        }
    }

    /// Shows what's selected while typing with `patch`'s values while the host
    /// is still choosing them, or as it is without any.
    pub fn preview_typing(&mut self, patch: Option<CharStyle>) -> anyhow::Result<()> {
        match &mut self.typing {
            Some(typing) => typing.preview(patch),
            None => Ok(()),
        }
    }

    /// What the host's ruby field does while typing.
    pub fn annotate_typing(&mut self, edit: &RubyEdit) -> anyhow::Result<()> {
        match &mut self.typing {
            Some(typing) => typing.annotate(edit),
            None => Ok(()),
        }
    }

    /// The input method's composition while typing, `selected` being the
    /// part it has selected; empty when it stops composing.
    pub fn compose(&mut self, text: &str, selected: Option<(usize, usize)>) -> anyhow::Result<()> {
        let selected = selected.map(|(start, end)| start..end);
        match &mut self.typing {
            Some(typing) => typing.compose(text, selected),
            None => Ok(()),
        }
    }

    /// Types `text` while typing, as the input method commits it.
    pub fn insert(&mut self, text: &str) -> anyhow::Result<()> {
        match &mut self.typing {
            Some(typing) => typing.insert(text),
            None => Ok(()),
        }
    }

    /// Pastes `text` while typing, as its own Undo step.
    pub fn paste(&mut self, text: &str) -> anyhow::Result<()> {
        match &mut self.typing {
            Some(typing) => typing.paste(text),
            None => Ok(()),
        }
    }

    /// Where the caret is while typing, in the window's physical pixels,
    /// for the input method's candidate window.
    pub fn caret_area(&self) -> Option<Rect> {
        let typing = self.typing.as_ref()?;
        let to_window =
            Affine::translate(self.view.viewport().origin().to_vec2()) * self.view.to_screen();
        let (caret, map) = (typing.caret(), typing.transform());
        Some(Rect::from_points(
            to_window * map.map(caret.p0)?,
            to_window * map.map(caret.p1)?,
        ))
    }

    /// Commits typing, as leaving the text does: the step that keeps it,
    /// none when nothing changed.
    pub fn finish_typing(&mut self) -> Vec<Effect> {
        let effects = self.commit_typing();
        self.apply(effects)
    }

    /// The project it edits, which a host letting it go commits its typing
    /// into.
    pub fn session(&self) -> &Arc<Mutex<Session>> {
        &self.session
    }

    /// Typing's commit, unapplied, for a press to answer.
    fn commit_typing(&mut self) -> Vec<Effect> {
        let (Some(typing), Some(snapshot)) = (self.typing.take(), &self.snapshot) else {
            return Vec::new();
        };
        let back = typing.back;
        let mut effects = typing.commit(snapshot.page());
        effects.extend(self.hand_back(back));
        effects
    }

    /// Picks `back` again, the tool the typing that ended came from, unless
    /// another tool was picked while it went on.
    fn hand_back(&mut self, back: Option<Tool>) -> Vec<Effect> {
        match back {
            Some(tool) if self.tool == Tool::Text => {
                self.tool = tool;
                vec![Effect::Tool(tool)]
            }
            _ => Vec::new(),
        }
    }

    /// A key the host passes while the canvas holds the keyboard, after a
    /// press on it, as Photoshop's document window takes the keys once
    /// clicked: what it does, or `None` for a key the canvas leaves to the
    /// host. While typing, the text takes its keys, repeats included. A
    /// transform or a box being dragged takes Shift, Ctrl, and Command,
    /// which change its snapping and its steps with the pointer still.
    /// Otherwise Delete and Backspace remove the direct selection tool's
    /// picked anchors, and a key whose press it took is its own until
    /// released, its repeats included, so a held key never reaches the host
    /// halfway.
    pub fn key(&mut self, event: &KeyboardEvent) -> anyhow::Result<Option<Vec<Effect>>> {
        if self.facing.is_some() {
            return Ok(None);
        }
        if let Some(typing) = &mut self.typing {
            return Ok(match typing.key(event)? {
                Keyed::Taken(effects) => Some(effects),
                Keyed::Commit => Some(self.finish_typing()),
                Keyed::Cancel => {
                    let back = self.typing.take().and_then(|typing| typing.back);
                    Some(self.hand_back(back))
                }
                Keyed::Pass => None,
            });
        }
        // Escape puts the view upright again with the rotate view tool, as
        // Photoshop's Reset View does.
        if self.tool == Tool::Rotate
            && event.state == KeyState::Down
            && event.key == Key::Named(NamedKey::Escape)
        {
            self.reset_turn();
            return Ok(Some(Vec::new()));
        }
        if self.follows_modifiers(event) {
            return Ok(Some(Vec::new()));
        }
        if self.held == Some(event.code) {
            if event.state == KeyState::Up {
                self.held = None;
            }
            return Ok(Some(Vec::new()));
        }
        if event.state != KeyState::Down {
            return Ok(None);
        }
        let effects = match event.key {
            Key::Named(NamedKey::Delete | NamedKey::Backspace) => self.delete_anchors(),
            _ => None,
        };
        if effects.is_some() {
            self.held = Some(event.code);
        }
        Ok(effects)
    }

    /// Whether the gesture running follows `event`, Shift, Ctrl, or Command
    /// pressed or let go, with the pointer where it is, which takes the key.
    /// The key's own flag comes from its state, as a platform may put it in
    /// the modifiers only after the key.
    fn follows_modifiers(&mut self, event: &KeyboardEvent) -> bool {
        let flag = match event.key {
            Key::Named(NamedKey::Shift) => Modifiers::SHIFT,
            Key::Named(NamedKey::Control) => Modifiers::CONTROL,
            Key::Named(NamedKey::Meta) => Modifiers::META,
            _ => return false,
        };
        let Some(mut sample) = self.pointer else {
            return false;
        };
        let Some(mut active) = self.gesture.take() else {
            return false;
        };
        sample.modifiers = event.modifiers;
        sample.modifiers.set(flag, event.state == KeyState::Down);
        let follows = self
            .context()
            .is_some_and(|cx| active.gesture.modified(&cx, sample));
        self.gesture = Some(active);
        follows
    }

    /// Removes the direct selection tool's picked anchors from the selected
    /// text's frame; `None` with another tool or no anchor picked.
    fn delete_anchors(&mut self) -> Option<Vec<Effect>> {
        if self.tool != Tool::DirectSelect || self.selection.anchors().is_empty() {
            return None;
        }
        let effects = tools::direct::delete(&self.context()?);
        self.selection.set_anchors(Vec::new());
        Some(self.apply(effects))
    }

    /// Drops a gesture in progress; it writes nothing.
    pub fn cancel(&mut self) {
        self.gesture = None;
        if let Some(typing) = &mut self.typing {
            typing.let_go();
        }
    }

    /// The pointer's shape, in CSS's names: the running gesture's, a
    /// selected layer's handle's under it, or the tool's own. `None` hides
    /// it, as the brush tools draw their own ring.
    pub fn cursor(&self) -> Option<CursorIcon> {
        if let Some(active) = &self.gesture {
            return active.gesture.cursor();
        }
        if self
            .pointer
            .is_some_and(|sample| self.view.on_ruler(sample.screen))
        {
            return Some(CursorIcon::Default);
        }
        if let (Some(typing), Some(sample)) = (&self.typing, self.pointer) {
            // What the pointer holding the text does, or a press there would.
            let cursor = match typing.drag.as_ref().map(|(_, drag)| drag) {
                Some(Drag::Select) => Some(CursorIcon::Text),
                Some(Drag::Move(_)) => Some(CursorIcon::Move),
                Some(Drag::Resize(resizing)) => Some(resizing.handle.cursor()),
                None => typing
                    .control()
                    .and_then(|control| control.handle_at(sample.page, &self.view))
                    .map(|handle| handle.cursor())
                    .or_else(|| moves(typing, &self.view, sample).then_some(CursorIcon::Move))
                    .or_else(|| {
                        let slack = self.view.page_length(TYPING_SLACK);
                        typing
                            .covers(sample.page, slack)
                            .then_some(CursorIcon::Text)
                    }),
            };
            if cursor.is_some() {
                return cursor;
            }
        }
        let mode = match (self.tool, self.pointer, self.context()) {
            (Tool::Select, Some(sample), Some(cx)) => {
                tools::select::grip(&cx, sample).map(|(_, mode)| mode)
            }
            _ => None,
        };
        mode.map_or(self.tool.cursor(), |mode| Some(mode.cursor()))
    }

    /// A pointer event in the window's physical pixels.
    pub fn input(&mut self, event: PointerEvent) -> anyhow::Result<Vec<Effect>> {
        if self.facing.is_some() {
            return Ok(Vec::new());
        }
        let effects = match event {
            PointerEvent::Down(PointerButtonEvent {
                button,
                pointer,
                state,
            }) => {
                // A touch or pen contact is the primary button, as W3C
                // Pointer Events gives it button 0; ui-events-winit sends
                // none.
                let contact = matches!(pointer.pointer_type, PointerType::Touch | PointerType::Pen)
                    .then_some(PointerButton::Primary);
                let button = button.or(contact);
                // Another button pressed while the press's own is held joins
                // it, as W3C Pointer Events gives a chorded button no
                // pointerdown.
                if let Some(held) = self.held(id(&pointer))
                    && Some(held) != button
                    && state.buttons.contains(held)
                {
                    return Ok(Vec::new());
                }
                let sample = self.view.sample(&pointer, &state);
                self.down(id(&pointer), button, sample)?
            }
            PointerEvent::Move(PointerUpdate {
                pointer,
                current,
                coalesced,
                ..
            }) => {
                // The positions since the last move, oldest first.
                let samples: Vec<Sample> = coalesced
                    .iter()
                    .chain([&current])
                    .map(|state| self.view.sample(&pointer, state))
                    .collect();
                self.moved(id(&pointer), &samples)?
            }
            PointerEvent::Up(PointerButtonEvent { pointer, state, .. }) => {
                // The press goes on until its own button is let go.
                if self
                    .held(id(&pointer))
                    .is_some_and(|held| state.buttons.contains(held))
                {
                    return Ok(Vec::new());
                }
                let sample = self.view.sample(&pointer, &state);
                self.up(id(&pointer), sample)?
            }
            PointerEvent::Cancel(_) => {
                self.cancel();
                Vec::new()
            }
            PointerEvent::Enter(_) => Vec::new(),
            PointerEvent::Leave(_) => {
                if self.gesture.is_none() {
                    self.pointer = None;
                    self.selection.set_hover(None);
                }
                Vec::new()
            }
            PointerEvent::Scroll(PointerScrollEvent {
                pointer,
                delta,
                state,
            }) => {
                let sample = self.view.sample(&pointer, &state);
                match self.context() {
                    Some(cx) => tools::pan::wheel(&cx, sample, delta),
                    None => Vec::new(),
                }
            }
            PointerEvent::Gesture(PointerGestureEvent {
                pointer,
                gesture,
                state,
            }) => {
                let sample = self.view.sample(&pointer, &state);
                match (gesture, self.context()) {
                    (PointerGesture::Pinch(delta), Some(cx)) => {
                        tools::pan::pinch(&cx, sample, delta)
                    }
                    _ => Vec::new(),
                }
            }
        };
        Ok(self.apply(effects))
    }

    /// What tools read: `None` before a frame is shown.
    fn context(&self) -> Option<Context<'_>> {
        Some(Context {
            view: &self.view,
            snapshot: self.snapshot.as_ref()?,
            selection: &self.selection,
            tool: self.tool,
            brush: self.brush,
            wand: self.wand,
            stamp: self.stamp,
            source: self.source,
            grid: self.grid,
            colors: self.colors,
            session: &self.session,
        })
    }

    fn down(
        &mut self,
        pointer: u64,
        button: Option<PointerButton>,
        sample: Sample,
    ) -> anyhow::Result<Vec<Effect>> {
        self.pointer = Some(sample);
        match &self.gesture {
            // Its release was lost, as outside the window: it ends here.
            Some(active) if active.pointer == pointer => {
                self.gesture = None;
            }
            // One gesture at a time: a second pointer waits.
            Some(_) => return Ok(Vec::new()),
            None => {}
        }
        if self.view.on_ruler(sample.screen) {
            return Ok(Vec::new());
        }
        let primary = button == Some(PointerButton::Primary);
        if primary && let Some(typing) = &mut self.typing {
            // A press on a box text's handle resizes the box; one with Ctrl or
            // just outside the text moves it; one on it puts its caret; one
            // away only commits it, whatever the tool, as Photoshop's Type
            // tool and its click to commit do.
            if let Some(control) = typing.control()
                && let Some(handle) = control.handle_at(sample.page, &self.view)
            {
                typing.start_resize(pointer, handle, control);
                return Ok(Vec::new());
            }
            if moves(typing, &self.view, sample) {
                typing.start_move(pointer, sample.page);
                return Ok(Vec::new());
            }
            if typing.covers(sample.page, self.view.page_length(TYPING_SLACK)) {
                typing.press(sample.page, sample.modifiers.shift(), sample.clicks);
                typing.drag = Some((pointer, Drag::Select));
                return Ok(Vec::new());
            }
            return Ok(self.commit_typing());
        }
        let Some(cx) = self.context() else {
            return Ok(Vec::new());
        };
        // The Type tool types into the text it's pressed on, as a double
        // click with the select tool does; with Shift it starts a new text
        // over it, as Photoshop's does.
        let types = (self.tool == Tool::Text && !sample.modifiers.shift())
            || (self.tool == Tool::Select && sample.clicks >= 2);
        if let Some((layer, text)) = (primary && types)
            .then(|| text_at(&cx, sample.page))
            .flatten()
        {
            let mut typing = Typing::layer(&self.renderer, cx.snapshot.project(), layer, &text)?;
            typing.press(sample.page, false, 1);
            typing.drag = Some((pointer, Drag::Select));
            let mut effects = vec![Effect::Selection(vec![layer])];
            // A double click with the select tool picks the type tool, as one
            // with Photoshop's Move tool does, and the select tool comes back
            // once that typing ends, as InDesign's Esc leaves a text frame
            // with its Selection tool. Photoshop keeps the Type tool, which
            // sent its users back to the toolbar after every edit.
            if self.tool != Tool::Text {
                typing.back = Some(self.tool);
                self.tool = Tool::Text;
                effects.push(Effect::Tool(Tool::Text));
            }
            self.typing = Some(typing);
            return Ok(effects);
        }
        let press = match (self.tool, button) {
            // The middle button pans whatever the tool, as the pan tool
            // does, and the host's Space held picks it.
            (_, Some(PointerButton::Auxiliary)) | (Tool::Pan, Some(PointerButton::Primary)) => {
                Press::starts(Gesture::Pan(Pan::new(sample, &self.view)))
            }
            (Tool::Rotate, Some(PointerButton::Primary)) => {
                Press::starts(Gesture::Turn(Turn::new(sample, &self.view)))
            }
            (Tool::Select, Some(PointerButton::Primary)) => tools::select::press(&cx, sample),
            (Tool::DirectSelect, Some(PointerButton::Primary)) => tools::direct::press(&cx, sample),
            (Tool::Marquee | Tool::Lasso, Some(PointerButton::Primary)) => {
                tools::mark::press(&cx, sample)
            }
            (Tool::Text, Some(PointerButton::Primary)) => {
                Press::starts(Gesture::Draft(Draft::new(&cx, sample)))
            }
            (Tool::Block, Some(PointerButton::Primary)) => {
                Press::starts(Gesture::Block(Draft::new(&cx, sample)))
            }
            (Tool::ColorPicker, Some(PointerButton::Primary)) => {
                Press::answers(tools::picker::pick(&cx, sample)?)
            }
            // The magic wand marks at its press, as Photoshop's does.
            (Tool::MagicWand, Some(PointerButton::Primary)) => {
                let (mode, size) = (Mode::held(sample.modifiers), cx.snapshot.size());
                if let Some(covered) = tools::wand::covered(&cx, sample)? {
                    self.area = Area::marked(self.area.take(), Some(covered), mode, size);
                    self.marked += 1;
                }
                Press::default()
            }
            // Alt-click sets where the clone stamp copies from, as
            // Photoshop's does.
            (Tool::CloneStamp, Some(PointerButton::Primary)) if sample.modifiers.alt() => {
                self.source = Some(Source::new(sample.page));
                Press::default()
            }
            (tool, Some(PointerButton::Primary)) if tool.is_brush() => {
                tools::brush::press(&cx, tool, sample)
            }
            // A pen's eraser end, W3C's eraser button, erases whatever the
            // tool, as the middle button pans.
            (_, Some(PointerButton::PenEraser)) => tools::brush::press(&cx, Tool::Eraser, sample),
            _ => Press::default(),
        };
        if let Some(gesture) = press.gesture {
            if let (Gesture::Stroke(stroke), Some(source)) = (&gesture, &mut self.source) {
                source.started(stroke, self.stamp);
            }
            self.gesture = Some(Active {
                pointer,
                button,
                gesture,
            });
        }
        if let Some(anchors) = press.anchors {
            self.selection.set_anchors(anchors);
        }
        Ok(press.effects)
    }

    /// What `pointer` does to the text being typed, while it holds it.
    fn typing_drag(&self, pointer: u64) -> Option<Drag> {
        self.typing.as_ref()?.dragging(pointer)
    }

    /// Follows the pointer holding the text being typed to `sample`, as
    /// `drag` does, a move's bounds and a resized side snapping as the select
    /// tool's do.
    fn follow_typing(&mut self, drag: &Drag, sample: &Sample) -> anyhow::Result<()> {
        let to = match (drag, self.context()) {
            (Drag::Move(moving), Some(cx)) => {
                tools::transform::carried(&cx, moving.bounds, moving.start, sample)
            }
            (Drag::Resize(resizing), Some(cx)) if resizing.control.upright() => {
                tools::transform::snapped(&cx, sample)
            }
            _ => sample.page,
        };
        match &mut self.typing {
            Some(typing) => typing.follow(to),
            None => Ok(()),
        }
    }

    /// The button holding `pointer`'s press: its gesture's, or the primary
    /// one holding the text typed into.
    fn held(&self, pointer: u64) -> Option<PointerButton> {
        match (&self.typing, &self.gesture) {
            (Some(typing), _) if typing.dragging(pointer).is_some() => Some(PointerButton::Primary),
            (_, Some(active)) if active.pointer == pointer => active.button,
            _ => None,
        }
    }

    /// The pointer passed through `samples`, oldest first.
    fn moved(&mut self, pointer: u64, samples: &[Sample]) -> anyhow::Result<Vec<Effect>> {
        let Some(&last) = samples.last() else {
            return Ok(Vec::new());
        };
        self.pointer = Some(last);
        if let Some(drag) = self.typing_drag(pointer) {
            self.follow_typing(&drag, &last)?;
            return Ok(Vec::new());
        }
        Ok(match self.gesture.take() {
            Some(mut active) if active.pointer == pointer => {
                let effects = match self.context() {
                    Some(cx) => active.gesture.moved(&cx, samples),
                    None => Vec::new(),
                };
                self.gesture = Some(active);
                effects
            }
            other => {
                let idle = other.is_none();
                self.gesture = other;
                // Only the select tool hovers, off the rulers; another
                // tool's move drops it.
                if idle {
                    let hover = match (self.tool, self.context()) {
                        (Tool::Select, Some(cx)) if !self.view.on_ruler(last.screen) => {
                            tools::select::hover(&cx, last.page)
                        }
                        _ => None,
                    };
                    self.selection.set_hover(hover);
                }
                Vec::new()
            }
        })
    }

    fn up(&mut self, pointer: u64, sample: Sample) -> anyhow::Result<Vec<Effect>> {
        if let Some(drag) = self.typing_drag(pointer) {
            // A move or a resize goes on to where the pointer lifts; a
            // selection stays as its last move left it.
            if !matches!(drag, Drag::Select) {
                self.follow_typing(&drag, &sample)?;
            }
            return Ok(match (&mut self.typing, &self.snapshot) {
                (Some(typing), Some(snapshot)) => typing.release(snapshot),
                _ => Vec::new(),
            });
        }
        if self
            .gesture
            .as_ref()
            .is_none_or(|active| active.pointer != pointer)
        {
            return Ok(Vec::new());
        }
        self.pointer = Some(sample);
        let Some(mut active) = self.gesture.take() else {
            return Ok(Vec::new());
        };
        let Some(cx) = self.context() else {
            return Ok(Vec::new());
        };
        let mut effects = active.gesture.moved(&cx, &[sample]);
        // A text drafted with the Type tool is typed into at once, with
        // nothing selected; committing adds it, selected.
        if let Gesture::Draft(draft) = &active.gesture {
            let text = draft.text(&cx);
            self.typing = Some(Typing::new_text(
                &self.renderer,
                cx.snapshot.project(),
                text,
            )?);
            effects.push(Effect::Selection(Vec::new()));
            return Ok(effects);
        }
        if let Gesture::Mark(mark) = &active.gesture {
            let size = cx.snapshot.size();
            let covered = coverage(&mark.shape(), size);
            self.area = Area::marked(self.area.take(), covered, mark.mode, size);
            self.marked += 1;
            return Ok(effects);
        }
        let picked = active.gesture.picked();
        effects.extend(active.gesture.finish(&cx)?);
        if let Some(anchors) = picked {
            self.selection.set_anchors(anchors);
        }
        Ok(effects)
    }

    /// Applies the effects on the canvas's own state, and passes on what
    /// the host should see: a selection only when it changed, and a camera
    /// as clamped.
    fn apply(&mut self, effects: Vec<Effect>) -> Vec<Effect> {
        effects
            .into_iter()
            .filter_map(|effect| match effect {
                Effect::Selection(ids) => self
                    .selection
                    .set(ids.clone())
                    .then_some(Effect::Selection(ids)),
                Effect::Camera(camera) => {
                    self.view.set_camera(camera);
                    Some(Effect::Camera(self.view.camera()))
                }
                Effect::Turn(turn) => {
                    self.view.set_turn(turn);
                    Some(Effect::Turn(turn))
                }
                effect => Some(effect),
            })
            .collect()
    }

    /// Redraws if what it would show changed, or the GPU it drew on was
    /// lost, and returns the texture; `None` when nothing changed or the
    /// viewport is empty.
    pub fn draw(&mut self) -> anyhow::Result<Option<&wgpu::Texture>> {
        let size = self.view.size();
        let (width, height) = (size.width as u32, size.height as u32);
        if width == 0 || height == 0 {
            return Ok(None);
        }
        let look = self.look();
        // A lost GPU's texture goes before a failed draw could leave it for
        // the window, which wgpu panics on sampling with the new GPU.
        self.target.take_if(|target| target.gpu.lost());
        let sized = self
            .target
            .as_ref()
            .is_some_and(|target| target.size() == (width, height));
        if sized && self.drawn.as_ref() == Some(&look) {
            return Ok(None);
        }
        let gpu = Gpu::get()?;
        let mut drawing = gpu.drawing(width as u16, height as u16);
        self.base(&mut drawing);
        self.page(&mut drawing)?;
        self.overlay(&mut drawing)?;
        let target = match self.target.take() {
            Some(target) if sized => target,
            _ => Target::new(&gpu, width, height)?,
        };
        let target = self.target.insert(target);
        drawing.render(&target.view)?;
        self.drawn = Some(look);
        Ok(Some(&target.texture))
    }

    /// Whether the brush's ring follows the pointer: with a brush tool, and
    /// through a stroke, which a pen's eraser end makes with any tool.
    fn ringed(&self) -> bool {
        self.tool.is_brush()
            || self
                .gesture
                .as_ref()
                .is_some_and(|active| matches!(active.gesture, Gesture::Stroke(_)))
    }

    /// Everything a draw reads.
    fn look(&self) -> Look {
        let gesture = self.gesture.as_ref().map(|active| &active.gesture);
        Look {
            size: self.view.size(),
            translation: self.view.camera().translation,
            zoom: self.view.camera().scale,
            turn: self.view.turn(),
            generation: self.generation,
            lifted: gesture.map_or_else(Vec::new, |gesture| gesture.lifted().to_vec()),
            scale: self.view.scale(),
            ruler: self.view.ruler(),
            colors: self.colors,
            tool: self.tool,
            brush: self.brush,
            grid: self.grid,
            story: self.story,
            original: self.original,
            selection: self.selection.ids().to_vec(),
            hover: self.selection.hover(),
            anchors: self.selection.anchors().to_vec(),
            area: self.marked,
            pointer: self
                .pointer
                .filter(|_| self.ringed() || self.view.ruler().is_some())
                .map(|sample| sample.screen),
            gesture: gesture.map_or(GestureLook::None, Gesture::look),
            typing: self
                .typing
                .as_ref()
                .map(|typing| (typing.version(), typing.caret_shows(Instant::now()))),
        }
    }

    /// The workspace around the page, and the page's white, a spread's
    /// both pages' as one sheet.
    fn base(&self, drawing: &mut Drawing) {
        let scene = &mut drawing.scene;
        scene.set_transform(Affine::IDENTITY);
        scene.set_paint(color(self.colors.workspace));
        scene.fill_rect(&self.view.size().to_rect());
        scene.set_transform(self.view.to_screen());
        scene.set_paint(Color::WHITE);
        scene.fill_rect(&self.page_size().to_rect());
    }

    /// Where the page and the facing page lie in the spread, each centred
    /// on its height: the page at the origin when nothing faces it.
    fn places(&self) -> (Vec2, Option<(&Snapshot, Vec2)>) {
        let Some((snapshot, facing)) = self.snapshot.as_ref().zip(self.facing.as_ref()) else {
            return (Vec2::ZERO, None);
        };
        let (page, beside) = (snapshot.size(), facing.snapshot.size());
        let height = page.height.max(beside.height);
        let top = |size: Size| (height - size.height) / 2.0;
        let (page_x, beside_x) = match facing.side {
            Side::Left => (beside.width, 0.0),
            Side::Right => (0.0, page.width),
        };
        (
            Vec2::new(page_x, top(page)),
            Some((&facing.snapshot, Vec2::new(beside_x, top(beside)))),
        )
    }

    /// The texture as last drawn.
    pub fn texture(&self) -> Option<&wgpu::Texture> {
        self.target.as_ref().map(|target| &target.texture)
    }

    /// The texture as last drawn, read back.
    pub fn snapshot(&self) -> anyhow::Result<RgbaImage> {
        let target = self.target.as_ref().context("the canvas hasn't drawn")?;
        target.gpu.read_texture(&target.texture)
    }

    /// The overlay: the grid, Story's frames and numbers, the gesture's
    /// preview, then the selection's outlines and handles, following a drag,
    /// the hover, the brush's ring, and over everything the rulers.
    fn overlay(&self, drawing: &mut Drawing) -> anyhow::Result<()> {
        if self.facing.is_some() {
            return Ok(());
        }
        let mut overlay = Overlay::new(drawing, &self.view, self.colors);
        let Some(cx) = self.context() else {
            return Ok(());
        };
        if self.grid.shown {
            overlay.grid(cx.snapshot.size().to_rect(), &self.grid);
        }
        let gesture = self.gesture.as_ref().map(|active| &active.gesture);
        let dragged = gesture.map(Gesture::dragged).unwrap_or_default();
        if self.story.shown {
            for (layer, control) in self.story_controls(&cx, &dragged) {
                overlay.story_frame(control, self.story.hovered == Some(layer));
            }
        }
        // A selected clean-up or mask is seen on its own in place of its
        // bounds: a mask as Photoshop's rubylith, half red over what it
        // hides, and a clean-up with the rest of the page greyed out.
        let part = self
            .selection
            .single()
            .and_then(|id| cx.snapshot.part(id).map(|part| (id, part)));
        if let Some((id, part)) = part {
            let frame = cx.snapshot.frame();
            let (tint, clear) = match part {
                Part::Cleanup => (
                    Color::from_rgba8(128, 128, 128, 153),
                    frame.layer(id).map(|drawn| drawn.cropped()),
                ),
                Part::Mask { cleanup } => (
                    Color::from_rgba8(255, 0, 0, 128),
                    frame.layer(cleanup).and_then(|drawn| drawn.mask()),
                ),
            };
            overlay.isolate(cx.snapshot.size().to_rect(), tint, clear.as_ref())?;
        }
        let isolated = part.map(|(id, _)| id);
        // The text typed into shows as typed, not as the page last drew it.
        let typed = self.typing.as_ref().and_then(Typing::target);
        if let Some(area) = &self.area {
            overlay.ants(area.edge());
        }
        if let Some(gesture) = gesture {
            gesture.preview(&cx, &mut overlay)?;
        }
        for &id in self
            .selection
            .ids()
            .iter()
            .filter(|&&id| Some(id) != isolated && Some(id) != typed)
        {
            if let Some(path) = cx.snapshot.outline(id) {
                overlay.outline(path);
            }
        }
        let selected: Vec<&Control> = cx
            .snapshot
            .controls()
            .iter()
            .filter(|control| {
                self.selection.contains(control.layer)
                    && Some(control.layer) != isolated
                    && Some(control.layer) != typed
            })
            .map(|control| {
                dragged
                    .iter()
                    .find(|moved| moved.layer == control.layer)
                    .unwrap_or(control)
            })
            .collect();
        let hovered = self
            .selection
            .hover()
            .filter(|&hover| !self.selection.contains(hover))
            .and_then(|hover| cx.snapshot.control(hover));
        for control in selected.iter().copied().chain(hovered) {
            overlay.control(control);
        }
        if self.tool == Tool::DirectSelect {
            // The selected text's frame and its anchors in place of its
            // handles; a drag's preview draws them where it puts them.
            if !gesture.is_some_and(Gesture::reshapes)
                && let Some(shape) = self
                    .selection
                    .single()
                    .and_then(|layer| tools::direct::Shape::of(&cx, layer))
            {
                overlay.anchors(&shape.outline(), &shape.anchors(), self.selection.anchors());
            }
        } else if let [control] = selected[..] {
            overlay.handles(control);
        }
        // Story's numbers over the selection's handles, so none hides behind
        // one; each carries the overflow mark its corner would, which shows
        // on the outlined frames' corners when they don't.
        if self.story.shown {
            self.story_numbers(&cx, &dragged, &mut overlay)?;
        } else {
            for control in selected.iter().copied().chain(hovered) {
                overlay.overflow(control);
            }
        }
        if let Some(typing) = &self.typing {
            let map = typing.transform();
            // A box shows its frame and its handles, as Photoshop's paragraph
            // type box does while its type is edited; other text, what it
            // covers.
            if let Some(control) = typing.control() {
                overlay.outline(control.outline());
                overlay.handles(&control);
            } else if let Some(bounds) =
                map.map_path(&typing.lettering().bounds().to_path(0.1), 0.1)
            {
                overlay.outline(&bounds);
            }
            let to_screen = Projection::from(self.view.to_screen()) * map;
            overlay.composing(&typing.composing(), to_screen, typing.vertical());
            if typing.caret_shows(Instant::now()) {
                overlay.caret(typing.caret(), to_screen);
            }
        }
        if self.ringed()
            && let Some(sample) = self.pointer
        {
            overlay.ring(sample.screen, self.brush.diameter);
        }
        if let Some(breadth) = self.view.ruler() {
            let pointer = self.pointer.map(|sample| sample.screen);
            overlay.rulers(breadth, &mut self.marks.borrow_mut(), pointer)?;
        }
        Ok(())
    }

    /// Each text in the scene's reading order, with its control: where a
    /// drag puts it while it's dragged, as its handles go.
    fn story_controls<'a>(
        &self,
        cx: &Context<'a>,
        dragged: &'a [Control],
    ) -> Vec<(LayerId, &'a Control)> {
        let snapshot = cx.snapshot;
        snapshot
            .story()
            .iter()
            .filter_map(|&(layer, _)| {
                let control = dragged.iter().find(|moved| moved.layer == layer);
                Some((layer, control.or_else(|| snapshot.control(layer))?))
            })
            .collect()
    }

    /// Each text's number in the scene's reading order, on its frame's
    /// top-left corner.
    fn story_numbers(
        &self,
        cx: &Context,
        dragged: &[Control],
        overlay: &mut Overlay,
    ) -> anyhow::Result<()> {
        let mut numbers = self.numbers.borrow_mut();
        for (index, &(layer, sfx)) in cx.snapshot.story().iter().enumerate() {
            let control = dragged.iter().find(|moved| moved.layer == layer);
            let Some(control) = control.or_else(|| cx.snapshot.control(layer)) else {
                continue;
            };
            let label = match numbers.entry((index + 1, sfx)) {
                Entry::Occupied(laid) => laid.into_mut(),
                Entry::Vacant(place) => {
                    // White on a filled pill, the theme's colour on an
                    // outlined one.
                    let fill = match sfx {
                        true => self.colors.selection,
                        false => Rgba([1.0, 1.0, 1.0, 1.0]),
                    };
                    match Label::new(&(index + 1).to_string(), 9.0, 600, fill)? {
                        Some(label) => place.insert(label),
                        None => continue,
                    }
                }
            };
            overlay.story_number(control, label, sfx)?;
        }
        Ok(())
    }

    /// The page's size, or a spread's both pages' side by side.
    fn page_size(&self) -> Size {
        let page = self.snapshot.as_ref().map_or(Size::ZERO, Snapshot::size);
        match &self.facing {
            Some(facing) => {
                let beside = facing.snapshot.size();
                Size::new(page.width + beside.width, page.height.max(beside.height))
            }
            None => page,
        }
    }

    /// The page as the viewport shows it, without the layers a gesture
    /// lifts; while typing, without the text typed into, which draws as
    /// typed over its selection's highlight.
    fn page(&self, drawing: &mut Drawing) -> anyhow::Result<()> {
        let Some(snapshot) = &self.snapshot else {
            return Ok(());
        };
        let typed = self
            .typing
            .as_ref()
            .and_then(Typing::target)
            .map(|layer| snapshot.frame().without(&[layer]));
        let scan = snapshot.frame().background().filter(|_| self.original);
        let scan = scan.map(|scan| scan.cropped());
        let under = self
            .gesture
            .as_ref()
            .and_then(|active| active.gesture.under());
        let frame = scan
            .as_ref()
            .or(under)
            .or(typed.as_ref())
            .unwrap_or(snapshot.frame());
        let (place, facing) = self.places();
        let viewport = self.view.size().to_rect();
        frame.paint(
            self.view.to_screen() * Affine::translate(place),
            viewport,
            drawing,
        )?;
        if let Some((facing, place)) = facing {
            facing.frame().paint(
                self.view.to_screen() * Affine::translate(place),
                viewport,
                drawing,
            )?;
        }
        if let Some(typing) = &self.typing {
            let map = Projection::from(self.view.to_screen()) * typing.transform();
            Overlay::new(drawing, &self.view, self.colors).highlight(&typing.highlight(), map);
            typing.lettering().draw(drawing, map)?;
        }
        Ok(())
    }
}

/// A pointer's id, 0 for one that has none.
fn id(pointer: &PointerInfo) -> u64 {
    pointer.pointer_id.map_or(0, |id| id.get_inner().get())
}

/// Whether a press at `sample` moves the text being typed: one with Ctrl,
/// or Command on macOS, or one just outside the text, as Photoshop's Type
/// tool moves it.
fn moves(typing: &Typing, view: &View, sample: Sample) -> bool {
    if tools::command(sample.modifiers) {
        return true;
    }
    let within = |reach| typing.covers(sample.page, view.page_length(reach));
    within(TYPING_SLACK + TYPING_MOVE) && !within(TYPING_SLACK)
}

/// The text a press at `page` types into: the topmost text or block it
/// picks, with what `typable` gives for it.
fn text_at(cx: &Context, page: Point) -> Option<(LayerId, Text)> {
    let layer = cx.snapshot.hit(page)?.layer;
    let text = typable(&cx.snapshot.page().layers, layer)?;
    Some((layer, text))
}

/// `layer`'s text as typing takes it: a text layer's, or a block's
/// translation, as the scene starts it when it has none.
fn typable(layers: &[Layer], layer: LayerId) -> Option<Text> {
    layers.iter().find_map(|found| match &found.content {
        _ if found.id != layer => typable(&found.children, layer),
        Content::Text(text) => Some((**text).clone()),
        Content::Block(block) => Some(
            block
                .translation
                .clone()
                .unwrap_or_else(|| block.source.blank()),
        ),
        _ => None,
    })
}
