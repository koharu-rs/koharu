//! Typing into a text on the canvas, as Photoshop's Type tool does: the
//! session holds the rich text as typed, its caret and selection, the style
//! held for what's typed next, and the input method's composition. The
//! renderer lays it out on every change, the canvas draws it in place of the
//! layer, and leaving commits it as one step, as Photoshop's "Edit Type
//! Layer". Offsets are UTF-8 offsets into its characters.

mod keys;
mod style;

use std::{ops::Range, time::Instant};

use icu_segmenter::{GraphemeClusterSegmenter, WordSegmenter, options::WordBreakInvariantOptions};
use koharu_renderer::{Lettering, Renderer};
use koharu_scene::{
    Bounds, CharStyle, Content, Edit, Frame as TextFrame, LayerId, Op, Page, Project, Projection,
    RichText, Text, Uuid,
};
use kurbo::{Affine, Line, Point, Rect, Vec2};

pub(crate) use self::keys::Keyed;
pub use self::style::{CharKey, RubyBase, RubyEdit, Typed};
use crate::{
    Effect, Tool,
    control::{Control, Handle},
    snapshot::{Snapshot, text_control},
    tools::{
        added,
        transform::{MINIMUM, resized},
    },
};

/// How long the caret shows, and then hides, as Windows blinks one.
const BLINK: u128 = 530;

/// What a session types into.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    /// A text layer, or a block's translation, which the scene adds when the
    /// block has none.
    Layer(LayerId),
    /// A new text, which the commit adds.
    New,
}

/// Which way through the text.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Way {
    Forward,
    Back,
}

/// What a step or a deletion takes at once.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unit {
    Grapheme,
    Word,
}

/// What Home and End go to the ends of.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scope {
    Line,
    Text,
}

/// What a pointer pressed on the text being typed does until it lifts.
#[derive(Clone)]
pub(crate) enum Drag {
    /// Selects across the text.
    Select,
    /// Moves the text, as Photoshop's Type tool does from just outside it
    /// or with Ctrl held.
    Move(Moving),
    /// Resizes a box text's box by a handle, as Photoshop's paragraph type
    /// box resizes while its type is edited.
    Resize(Resizing),
}

#[derive(Clone, Copy)]
pub(crate) struct Moving {
    pub start: Point,
    /// The text's bounds on the page when the move started, which snap as a
    /// move's do.
    pub bounds: Rect,
    /// The text's place when the move started.
    from: Projection,
    by: Vec2,
}

#[derive(Clone)]
pub(crate) struct Resizing {
    pub handle: Handle,
    /// The text's control when the drag started, which the box resizes from.
    pub control: Control,
    /// The box the drag has given it so far.
    local: Option<Rect>,
    /// Its frame and layout when the drag started, which a cancel puts back.
    from: (TextFrame, Lettering),
}

/// The content and selection at a step of Undo or Redo while typing.
struct Kept {
    content: RichText,
    caret: usize,
    anchor: usize,
}

/// A change typing repeats, which undoes as one while it runs on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Run {
    Insert,
    Delete,
}

/// The input method's text while it composes.
struct Composition {
    text: String,
    /// The part it has selected, in its own offsets.
    selected: Option<Range<usize>>,
}

pub(crate) struct Typing {
    renderer: Renderer,
    /// The project the text is in, whose faces it's laid out in.
    project: Project,
    target: Target,
    /// The text typed into: its frame, transform, and style. Its content is
    /// `content`.
    base: Text,
    /// The content as the session found it, so leaving it unchanged
    /// commits nothing.
    original: RichText,
    content: RichText,
    caret: usize,
    anchor: usize,
    /// The marks the next character typed takes, set at the caret.
    held: Option<CharStyle>,
    /// Whether a key was pressed since typing started; one held from before
    /// only repeats.
    pressed: bool,
    /// While the ruby field is open, the base it's on and the content it
    /// opened on, which each ruby typed is set in anew: a half-typed one that
    /// matches its neighbour's would join the two bases.
    annotating: Option<(Range<usize>, RichText)>,
    composition: Option<Composition>,
    /// Values the host is still choosing for the selected characters, which
    /// show on them while the content stays as it is.
    trial: Option<CharStyle>,
    /// Where moving up and down keeps the caret along the lines.
    goal: Option<f64>,
    /// When the caret last moved, which it blinks from.
    since: Instant,
    /// Undo's steps while typing, newest last, and Redo's after an undo.
    undone: Vec<Kept>,
    redone: Vec<Kept>,
    /// The change made last, while the caret hasn't moved since.
    run: Option<Run>,
    /// Bumped by every change it shows.
    version: u64,
    lettering: Lettering,
    /// The pointer pressed on it, and what it does until it lifts.
    pub drag: Option<(u64, Drag)>,
    /// The tool a double click picked the Text tool from to type into it,
    /// which the canvas picks again once typing ends.
    pub back: Option<Tool>,
}

impl Typing {
    /// Typing into `layer`'s `text`, of `project`.
    pub fn layer(
        renderer: &Renderer,
        project: &Project,
        layer: LayerId,
        text: &Text,
    ) -> anyhow::Result<Self> {
        Self::start(
            renderer,
            project,
            Target::Layer(layer),
            text.clone(),
            text.content.clone(),
        )
    }

    /// Typing a new text into `project`, `text` giving its frame and place.
    pub fn new_text(renderer: &Renderer, project: &Project, text: Text) -> anyhow::Result<Self> {
        Self::start(renderer, project, Target::New, text, RichText::default())
    }

    fn start(
        renderer: &Renderer,
        project: &Project,
        target: Target,
        base: Text,
        content: RichText,
    ) -> anyhow::Result<Self> {
        let lettering = renderer.lettering(
            project,
            LayerId(Uuid::nil()),
            &Text {
                content: content.clone(),
                ..base.clone()
            },
        )?;
        Ok(Self {
            renderer: renderer.clone(),
            project: project.clone(),
            target,
            base,
            original: content.clone(),
            content,
            caret: 0,
            anchor: 0,
            held: None,
            pressed: false,
            annotating: None,
            composition: None,
            trial: None,
            goal: None,
            since: Instant::now(),
            undone: Vec::new(),
            redone: Vec::new(),
            run: None,
            version: 0,
            lettering,
            drag: None,
            back: None,
        })
    }

    /// The layer typed into; `None` for a new text.
    pub fn target(&self) -> Option<LayerId> {
        match self.target {
            Target::Layer(layer) => Some(layer),
            Target::New => None,
        }
    }

    /// Takes the text's frame, place, and style again from `text`, as
    /// another change left them, keeping what's typed.
    pub fn rebase(&mut self, project: &Project, text: &Text) -> anyhow::Result<()> {
        self.project = project.clone();
        self.base = text.clone();
        self.relay_annotating()
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn vertical(&self) -> bool {
        self.base.direction == koharu_scene::Direction::Vertical
    }

    /// From the text's own coordinates to the page.
    pub fn transform(&self) -> Projection {
        self.base.transform
    }

    /// The page point `page` in the text's own coordinates; `None` where
    /// the text's map has no inverse, or past its horizon.
    fn local(&self, page: Point) -> Option<Point> {
        self.transform().inverse()?.map(page)
    }

    pub fn lettering(&self) -> &Lettering {
        &self.lettering
    }

    /// Whether the caret shows at `now`: it blinks, and shows for a while
    /// after each change.
    pub fn caret_shows(&self, now: Instant) -> bool {
        (now.duration_since(self.since).as_millis() / BLINK).is_multiple_of(2)
    }

    /// The caret, in the text's own coordinates: after the composition's
    /// selected part while one composes.
    pub fn caret(&self) -> Line {
        let within = self.composition.as_ref().map_or(0, |composition| {
            composition
                .selected
                .as_ref()
                .map_or(composition.text.len(), |selected| selected.end)
        });
        self.lettering.caret(self.caret + within)
    }

    /// The selection's rectangles, in the text's own coordinates; none
    /// while the input method composes.
    pub fn highlight(&self) -> Vec<Rect> {
        match self.composition {
            Some(_) => Vec::new(),
            None => self.lettering.selection(self.selected()),
        }
    }

    /// The composition's rectangles, each with whether it's the part the
    /// input method has selected, in the text's own coordinates.
    pub fn composing(&self) -> Vec<(Rect, bool)> {
        let Some(composition) = &self.composition else {
            return Vec::new();
        };
        let at = self.caret;
        let mut rects: Vec<(Rect, bool)> = self
            .lettering
            .selection(at..at + composition.text.len())
            .into_iter()
            .map(|rect| (rect, false))
            .collect();
        if let Some(selected) = &composition.selected {
            rects.extend(
                self.lettering
                    .selection(at + selected.start..at + selected.end)
                    .into_iter()
                    .map(|rect| (rect, true)),
            );
        }
        rects
    }

    /// Whether `page` lies on the text, within `slack` page pixels of what
    /// it covers.
    pub fn covers(&self, page: Point, slack: f64) -> bool {
        self.local(page).is_some_and(|point| {
            self.lettering
                .bounds()
                .inflate(slack, slack)
                .contains(point)
        })
    }

    /// The selected range, in order.
    fn selected(&self) -> Range<usize> {
        self.caret.min(self.anchor)..self.caret.max(self.anchor)
    }

    /// The text as it shows: the content with the composition at the caret, or
    /// with the values being chosen on the selection.
    fn shown(&self) -> Text {
        let content = match (&self.composition, &self.trial) {
            (Some(composition), _) => {
                self.content
                    .spliced(self.caret..self.caret, &composition.text, &self.marks())
            }
            (None, Some(trial)) => self.content.marked(self.selected(), trial),
            (None, None) => self.content.clone(),
        };
        Text {
            content,
            ..self.base.clone()
        }
    }

    /// Lays the shown text out again after a change, which ends a preview.
    fn relay(&mut self) -> anyhow::Result<()> {
        self.trial = None;
        self.lay_out()?;
        self.touch();
        Ok(())
    }

    fn lay_out(&mut self) -> anyhow::Result<()> {
        self.lettering =
            self.renderer
                .lettering(&self.project, LayerId(Uuid::nil()), &self.shown())?;
        Ok(())
    }

    /// Lays it out again as `relay` does, the ruby field staying open.
    fn relay_annotating(&mut self) -> anyhow::Result<()> {
        let annotating = self.annotating.take();
        self.relay()?;
        self.annotating = annotating;
        Ok(())
    }

    /// Marks a change the caret shows from, which closes the ruby field and
    /// ends a run of typing or deleting.
    fn touch(&mut self) {
        self.annotating = None;
        self.run = None;
        self.version += 1;
        self.since = Instant::now();
    }

    /// Keeps the content and selection for Undo before a change, unless it
    /// goes on the run of `run` the last one started, as a word typed or
    /// deleted undoes at once.
    fn keep(&mut self, run: Option<Run>) {
        if run.is_none() || run != self.run {
            let kept = self.kept();
            self.undone.push(kept);
        }
        self.redone.clear();
    }

    fn kept(&self) -> Kept {
        Kept {
            content: self.content.clone(),
            caret: self.caret,
            anchor: self.anchor,
        }
    }

    /// Takes the text back to before its last change while typing, or
    /// forward to after the last one undone.
    pub fn retrace(&mut self, way: Way) -> anyhow::Result<()> {
        self.settle();
        let (from, to) = match way {
            Way::Back => (&mut self.undone, &mut self.redone),
            Way::Forward => (&mut self.redone, &mut self.undone),
        };
        let Some(kept) = from.pop() else {
            return Ok(());
        };
        to.push(Kept {
            content: std::mem::replace(&mut self.content, kept.content),
            caret: std::mem::replace(&mut self.caret, kept.caret),
            anchor: std::mem::replace(&mut self.anchor, kept.anchor),
        });
        self.held = None;
        self.goal = None;
        self.relay()
    }

    /// The marks a character typed now takes: what the caret holds, the
    /// first selected character's, or the one's before the caret.
    fn marks(&self) -> CharStyle {
        if let Some(held) = &self.held {
            return held.clone();
        }
        let range = self.selected();
        let plain = self.content.text();
        let at = match range.is_empty() {
            true => range.start,
            false => next_grapheme(&plain, range.start),
        };
        self.content.marks_at(at)
    }

    /// Types `text` over the selection.
    pub fn insert(&mut self, text: &str) -> anyhow::Result<()> {
        self.keep(Some(Run::Insert));
        let range = self.selected();
        let marks = self.marks();
        self.content = self.content.spliced(range.clone(), text, &marks);
        self.caret = range.start + text.len();
        self.anchor = self.caret;
        self.held = None;
        self.goal = None;
        self.relay()?;
        self.run = Some(Run::Insert);
        Ok(())
    }

    /// Pastes `text` over the selection as its own Undo step, apart from
    /// the typing before and after it.
    pub fn paste(&mut self, text: &str) -> anyhow::Result<()> {
        self.run = None;
        self.insert(text)?;
        self.run = None;
        Ok(())
    }

    /// Deletes the selection, or with none, the `unit` beside the caret.
    pub fn delete(&mut self, way: Way, unit: Unit) -> anyhow::Result<()> {
        let selection = self.selected();
        let range = match (selection.is_empty(), way) {
            (false, _) => selection,
            (true, Way::Forward) => self.caret..self.beside(way, unit),
            (true, Way::Back) => self.beside(way, unit)..self.caret,
        };
        self.remove(range)
    }

    /// Takes `range` out of the text; an empty one leaves it as it is.
    fn remove(&mut self, range: Range<usize>) -> anyhow::Result<()> {
        if range.is_empty() {
            return Ok(());
        }
        self.keep(Some(Run::Delete));
        self.content = self
            .content
            .spliced(range.clone(), "", &CharStyle::default());
        self.caret = range.start;
        self.anchor = range.start;
        self.goal = None;
        self.relay()?;
        self.run = Some(Run::Delete);
        Ok(())
    }

    /// Puts the caret at `offset`, moving only the caret when `extend`, so
    /// the selection runs from where it was anchored.
    fn place(&mut self, offset: usize, extend: bool) {
        self.caret = offset;
        if !extend {
            self.anchor = offset;
        }
        self.held = None;
        self.touch();
    }

    /// The offset a `unit` from the caret.
    fn beside(&self, way: Way, unit: Unit) -> usize {
        let plain = self.content.text();
        match (way, unit) {
            (Way::Forward, Unit::Grapheme) => next_grapheme(&plain, self.caret),
            (Way::Back, Unit::Grapheme) => previous_grapheme(&plain, self.caret),
            (Way::Forward, Unit::Word) => next_word(&plain, self.caret),
            (Way::Back, Unit::Word) => previous_word(&plain, self.caret),
        }
    }

    /// The caret a `unit` on through the text, or back.
    pub fn step(&mut self, way: Way, unit: Unit, extend: bool) {
        let selection = self.selected();
        let to = match (extend || selection.is_empty(), way) {
            (true, _) => self.beside(way, unit),
            // Without Shift, an arrow first collapses a selection to its
            // side.
            (false, Way::Forward) => selection.end,
            (false, Way::Back) => selection.start,
        };
        self.goal = None;
        self.place(to, extend);
    }

    /// The caret a line on, or back, keeping its place along the lines; at
    /// the last line or the first, to the text's end or start.
    pub fn line(&mut self, way: Way, extend: bool) {
        let along = *self
            .goal
            .get_or_insert_with(|| self.lettering.along(self.caret));
        let line = self.lettering.line(self.caret);
        let to = match way {
            Way::Forward if line + 1 < self.lettering.lines() => {
                self.lettering.nearest(line + 1, along)
            }
            Way::Forward => self.content.text().len(),
            Way::Back if line > 0 => self.lettering.nearest(line - 1, along),
            Way::Back => 0,
        };
        self.place(to, extend);
    }

    /// The caret to the end of `scope`, or back to its start.
    pub fn edge(&mut self, way: Way, scope: Scope, extend: bool) {
        let line = self.lettering.line_text(self.lettering.line(self.caret));
        let to = match (way, scope) {
            (Way::Forward, Scope::Text) => self.content.text().len(),
            (Way::Back, Scope::Text) => 0,
            (Way::Forward, Scope::Line) => line.end,
            (Way::Back, Scope::Line) => line.start,
        };
        self.goal = None;
        self.place(to, extend);
    }

    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.caret = self.content.text().len();
        self.held = None;
        self.goal = None;
        self.touch();
    }

    pub fn selected_text(&self) -> String {
        self.content.text()[self.selected()].to_owned()
    }

    /// A press at `page`: the caret there, the selection out to it when
    /// `extend`, or what Photoshop's Type tool selects at more clicks: the
    /// word there at two, its line at three, and its paragraph at four.
    pub fn press(&mut self, page: Point, extend: bool, clicks: u8) {
        self.settle();
        let offset = self.hit(page);
        self.goal = None;
        let text = self.content.text();
        let range = match clicks {
            0 | 1 => return self.place(offset, extend),
            2 => word_at(&text, offset),
            3 => self.lettering.line_text(self.lettering.line(offset)),
            _ => paragraph_at(&text, offset),
        };
        self.anchor = range.start;
        self.place(range.end, true);
    }

    /// A box text's control while it's typed, whose handles resize its box,
    /// as Photoshop's paragraph type box offers them while its type is
    /// edited; none for point or path text, nor a turn.
    pub fn control(&self) -> Option<Control> {
        if !matches!(self.base.frame, TextFrame::Box { .. }) {
            return None;
        }
        let layer = self.target().unwrap_or(LayerId(Uuid::nil()));
        let mut control = text_control(layer, &self.base, Some(self.lettering.resolved()), false)?;
        control.rotates = false;
        Some(control)
    }

    /// `pointer`, pressed at `page`, moves the text.
    pub fn start_move(&mut self, pointer: u64, page: Point) {
        let moving = Moving {
            start: page,
            // The press itself where the text's perspective can't map them.
            bounds: self
                .base
                .transform
                .map_rect(self.lettering.bounds())
                .unwrap_or(Rect::from_points(page, page)),
            from: self.base.transform,
            by: Vec2::ZERO,
        };
        self.drag = Some((pointer, Drag::Move(moving)));
    }

    /// `pointer` resizes the box by `control`'s `handle`.
    pub fn start_resize(&mut self, pointer: u64, handle: Handle, control: Control) {
        let resizing = Resizing {
            handle,
            control,
            local: None,
            from: (self.base.frame.clone(), self.lettering.clone()),
        };
        self.drag = Some((pointer, Drag::Resize(resizing)));
    }

    /// What `pointer` does, while it holds the text.
    pub fn dragging(&self, pointer: u64) -> Option<Drag> {
        let (by, drag) = self.drag.as_ref()?;
        (*by == pointer).then(|| drag.clone())
    }

    /// Follows the pointer holding the text to `to` on the page: the
    /// selection out to it, the text carried as far as it went, or the box
    /// resized to it with the text laid out in it again.
    pub fn follow(&mut self, to: Point) -> anyhow::Result<()> {
        match &mut self.drag {
            Some((_, Drag::Select)) => {
                let offset = self.hit(to);
                if offset != self.caret {
                    self.place(offset, true);
                }
            }
            Some((_, Drag::Move(moving))) => {
                moving.by = to - moving.start;
                self.base.transform = Projection::from(Affine::translate(moving.by)) * moving.from;
                self.version += 1;
            }
            Some((_, Drag::Resize(resizing))) => {
                let local = resizing.control.resize_to(resizing.handle, to, MINIMUM);
                resizing.local = Some(local);
                if let TextFrame::Box { bounds, .. } = &mut self.base.frame {
                    *bounds = Bounds {
                        x: local.x0,
                        y: local.y0,
                        width: local.width(),
                        height: local.height(),
                    };
                }
                return self.relay();
            }
            None => {}
        }
        Ok(())
    }

    /// Lets go of the text: the step that carries a layer's text where a
    /// move left it, or gives it the box a resize left; none for a
    /// selection, nor for a new text, which its commit adds as it is.
    pub fn release(&mut self, snapshot: &Snapshot) -> Vec<Effect> {
        let (Some((_, drag)), Target::Layer(layer)) = (self.drag.take(), self.target) else {
            return Vec::new();
        };
        let (label, op) = match drag {
            Drag::Move(moving) if moving.by != Vec2::ZERO => {
                let transform = Affine::translate(moving.by).into();
                let op = Op::TransformLayer {
                    layer: layer.into(),
                    transform,
                };
                ("move", Some(op))
            }
            Drag::Resize(Resizing {
                control,
                local: Some(local),
                ..
            }) if local != control.local() => ("resize", resized(snapshot, &control, local)),
            _ => return Vec::new(),
        };
        op.map(|op| {
            Effect::Edit(Edit {
                label: label.to_owned(),
                ops: vec![op],
            })
        })
        .into_iter()
        .collect()
    }

    /// Lets go of the text as a cancelled gesture is dropped: a move or a
    /// resize goes back, and a selection made stays.
    pub fn let_go(&mut self) {
        match self.drag.take() {
            Some((_, Drag::Move(moving))) => self.base.transform = moving.from,
            Some((
                _,
                Drag::Resize(Resizing {
                    from: (frame, lettering),
                    ..
                }),
            )) => {
                self.base.frame = frame;
                self.lettering = lettering;
            }
            _ => return,
        }
        self.version += 1;
    }

    /// The offset nearest `page`; the caret's own past the horizon.
    fn hit(&self, page: Point) -> usize {
        self.local(page)
            .map_or(self.caret, |point| self.lettering.hit(point))
    }

    /// Styles the selection with `patch`'s values; at a caret, holds them
    /// for what's typed next, as Photoshop's Character panel does.
    pub fn style(&mut self, patch: &CharStyle) -> anyhow::Result<()> {
        let range = self.selected();
        if range.is_empty() {
            self.held = Some(patch.or(&self.marks()));
            self.touch();
            return Ok(());
        }
        self.keep(None);
        self.content = self.content.marked(range, patch);
        self.relay()
    }

    /// Shows the selection with `patch`'s values while the host is still
    /// choosing them, or as it is without any: the content and Undo's steps
    /// stay as they are. A caret has no characters to show them on.
    pub fn preview(&mut self, patch: Option<CharStyle>) -> anyhow::Result<()> {
        self.trial = patch.filter(|_| !self.selected().is_empty());
        self.lay_out()?;
        self.version += 1;
        Ok(())
    }

    /// What a ruby goes over: the base the ruby field is on, the selection but
    /// the white space at its ends, or the base of the character before the
    /// caret, or of the first at the start.
    fn base(&self) -> Option<Range<usize>> {
        if let Some((base, _)) = &self.annotating {
            return Some(base.clone());
        }
        let range = self.selected();
        if !range.is_empty() {
            let plain = self.content.text();
            let selected = &plain[range.clone()];
            let start = range.end - selected.trim_start().len();
            let end = range.start + selected.trim_end().len();
            return (start < end).then_some(start..end);
        }
        let at = range.start;
        self.content
            .ruby()
            .into_iter()
            .map(|(base, _)| base)
            .find(|base| at <= base.end && (base.start < at || at == 0 && base.start == 0))
    }

    /// What the ruby field does: it opens on a base, and sets its ruby until it
    /// closes.
    pub fn annotate(&mut self, edit: &RubyEdit) -> anyhow::Result<()> {
        match edit {
            RubyEdit::Open => {
                self.settle();
                self.relay()?;
                self.annotating = self.base().map(|base| (base, self.content.clone()));
            }
            RubyEdit::Set { ruby } => {
                let Some((base, opened)) = &self.annotating else {
                    return Ok(());
                };
                // The field's first ruby keeps the text it opened on for Undo.
                let first = self.content == *opened;
                let annotated = opened.annotated(base.clone(), ruby.as_deref());
                if first {
                    self.keep(None);
                }
                self.content = annotated;
                self.relay_annotating()?;
            }
            RubyEdit::Keep => self.touch(),
            RubyEdit::Cancel => {
                let Some((_, opened)) = self.annotating.take() else {
                    return Ok(());
                };
                // A ruby cancelled leaves no step.
                if self
                    .undone
                    .last()
                    .is_some_and(|kept| kept.content == opened)
                {
                    self.undone.pop();
                }
                self.content = opened;
                self.relay()?;
            }
        }
        Ok(())
    }

    /// The input method's text as it composes, empty when it stops; it
    /// replaces the selection.
    pub fn compose(&mut self, text: &str, selected: Option<Range<usize>>) -> anyhow::Result<()> {
        let composition = match text {
            "" => None,
            text => Some(Composition {
                text: text.to_owned(),
                selected,
            }),
        };
        if composition.is_some() && self.composition.is_none() {
            self.remove(self.selected())?;
        }
        self.composition = composition;
        self.relay()
    }

    /// Types what the input method composed, as a press or leaving it does.
    fn settle(&mut self) {
        if let Some(composition) = self.composition.take() {
            self.keep(Some(Run::Insert));
            let marks = self.marks();
            self.content = self
                .content
                .spliced(self.caret..self.caret, &composition.text, &marks);
            self.caret += composition.text.len();
            self.anchor = self.caret;
        }
    }

    /// What the host shows for it.
    pub fn typed(&self) -> Typed {
        let base = &self.base.style.chars;
        let range = self.selected();
        let (chars, mixed) = match range.is_empty() {
            true => style::shared(std::iter::once(self.marks().or(base))),
            false => {
                let mut start = 0;
                style::shared(self.content.0.iter().filter_map(|span| {
                    let (from, to) = (start, start + span.insert.len());
                    start = to;
                    (from < range.end && range.start < to).then(|| span.attributes.or(base))
                }))
            }
        };
        Typed {
            layer: self.target(),
            chars,
            mixed,
            base: self.base().map(|base| RubyBase {
                ruby: self
                    .content
                    .ruby()
                    .into_iter()
                    .find(|(of, _)| of.start <= base.start && base.end <= of.end)
                    .map(|(_, ruby)| ruby.to_owned()),
                text: self.content.text()[base].to_owned(),
            }),
            annotating: self.annotating.is_some(),
        }
    }

    /// The step that keeps what was typed into `page`: none when nothing
    /// changed, or a new text was left empty.
    pub fn commit(mut self, page: &Page) -> Vec<Effect> {
        self.settle();
        let edit = |label: &str, ops: Vec<Op>| {
            Effect::Edit(Edit {
                label: label.to_owned(),
                ops,
            })
        };
        let spans = |layer: LayerId, content: RichText| Op::SetRichText {
            layer: layer.into(),
            spans: content.0,
        };
        match self.target {
            Target::Layer(layer) if self.content != self.original => {
                vec![edit("set_text", vec![spans(layer, self.content)])]
            }
            Target::New if !self.content.0.is_empty() => {
                let text = Text {
                    content: self.content,
                    ..self.base
                };
                let (id, add) = added(page, None, Content::Text(Box::new(text)));
                vec![edit("add_text", vec![add]), Effect::Selection(vec![id])]
            }
            _ => Vec::new(),
        }
    }
}

/// The grapheme boundary after `at`, or the text's end.
fn next_grapheme(text: &str, at: usize) -> usize {
    GraphemeClusterSegmenter::new()
        .segment_str(text)
        .find(|&boundary| boundary > at)
        .unwrap_or(text.len())
}

/// The grapheme boundary before `at`, or the start.
fn previous_grapheme(text: &str, at: usize) -> usize {
    GraphemeClusterSegmenter::new()
        .segment_str(text)
        .take_while(|&boundary| boundary < at)
        .last()
        .unwrap_or(0)
}

/// `text`'s segments between word boundaries, each with whether it's a word.
fn words(text: &str) -> Vec<(Range<usize>, bool)> {
    let mut start = 0;
    WordSegmenter::new_auto(WordBreakInvariantOptions::default())
        .segment_str(text)
        .iter_with_word_type()
        .filter(|&(boundary, _)| boundary > 0)
        .map(|(end, kind)| {
            let segment = start..end;
            start = end;
            (segment, kind.is_word_like())
        })
        .collect()
}

/// The end of the next word after `at`, or the text's end.
fn next_word(text: &str, at: usize) -> usize {
    words(text)
        .into_iter()
        .find(|(segment, word)| *word && segment.end > at)
        .map_or(text.len(), |(segment, _)| segment.end)
}

/// The start of the word before `at`, or the start.
fn previous_word(text: &str, at: usize) -> usize {
    words(text)
        .into_iter()
        .rev()
        .find(|(segment, word)| *word && segment.start < at)
        .map_or(0, |(segment, _)| segment.start)
}

/// The paragraph `at` is in: from the line break before it to the one after,
/// neither included.
fn paragraph_at(text: &str, at: usize) -> Range<usize> {
    let start = text[..at].rfind('\n').map_or(0, |found| found + 1);
    let end = text[at..].find('\n').map_or(text.len(), |found| at + found);
    start..end
}

/// The segment a double click at `at` selects: the one it's in, or the one
/// it ends at the text's end.
fn word_at(text: &str, at: usize) -> Range<usize> {
    words(text)
        .into_iter()
        .map(|(segment, _)| segment)
        .find(|segment| segment.contains(&at) || segment.end == text.len() && at == text.len())
        .unwrap_or(at..at)
}
