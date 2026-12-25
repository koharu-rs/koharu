//! A pet: her rig, where she stands on the desktop, and what she does next.
//!
//! Places are in the desktop's physical pixels, y down, and hers is the
//! point between her feet. Lengths of hers are in the rig's units, which
//! `scale` turns into pixels.

use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
};

use anyhow::{Context as _, Result, ensure};
use kurbo::{Point, Rect, Size, Vec2};
use spine2d::{
    AnimationEventRecord, AnimationState, AnimationStateData, AnimationStateEvent, Atlas,
    BlendMode, DrawList, Physics, Skeleton, SkeletonData, SkeletonRenderer,
};

use crate::{Character, Manifest, PetId};

/// How tall she is, in the rig's units.
const HEIGHT: f64 = 1000.0;
/// How far she reaches to each side for a stroke or a press, and how near a
/// screen's edge she goes.
const REACH: f64 = 360.0;
/// The pull that drops her, in units a second each second.
const GRAVITY: f64 = 11300.0;
/// How far the pointer strokes before it's a pat, in units.
const PAT: f64 = 700.0;
/// Seconds without a stroke that end a pat.
const PAT_ENDS: f32 = 0.7;
/// How far a press moves before it picks her up, in logical pixels.
const DRAG: f64 = 6.0;
/// The seconds clicks count together for, and how many she takes.
const CLICKS: (f32, usize) = (4.0, 3);
/// Seconds with nothing happening before she falls asleep.
const SLEEPY: f32 = 600.0;
/// The clip a click interrupts with `clickWhileReading`.
const READING: &str = "read";

/// A screen she can stand on: its work area, whose bottom is her floor, and
/// its physical pixels to a logical one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub rect: Rect,
    pub scale: f64,
}

/// What Koharu is busy with, which she does too until it's over.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Mood {
    #[default]
    Free,
    Translating,
    Cleaning,
    Waiting,
}

/// Something that happened, which she shows for a while.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reaction {
    Done,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Doing {
    /// What the mood calls for, or something of her own.
    Rest,
    /// Something she was made to do.
    Act,
    Walk {
        to: f64,
    },
    Pat,
    Held,
    Fall {
        speed: f64,
    },
}

pub struct Pet {
    character: Character,
    pub(crate) atlas: Atlas,
    /// The folder of her atlas's pages.
    pub(crate) pages: PathBuf,
    skeleton: Skeleton,
    state: AnimationState,
    renderer: SkeletonRenderer,
    pub(crate) draws: DrawList,
    events: Vec<AnimationEventRecord>,
    /// What her clips cover, in units from her feet, y up.
    extent: Rect,

    /// Her height in logical pixels.
    size: f64,
    /// Physical pixels to a unit, on the screen she's on.
    pub(crate) scale: f64,
    feet: Point,
    /// The clips face the viewer's left, so 1 faces left and -1 right.
    face: f64,
    /// How her head turns toward the pointer.
    look: Vec2,

    doing: Doing,
    clip: String,
    /// Whether the clip came to its end in the last tick, where the next
    /// one starts without a jump.
    ended: bool,
    /// Seconds left of what she does.
    left: f32,
    mood: Mood,
    reaction: Option<Reaction>,
    /// Seconds since anything happened to her.
    quiet: f32,

    pointer: Option<Point>,
    /// Where the press on her began, until it ends.
    pressed: Option<Point>,
    stroked: f64,
    /// Seconds since the last stroke.
    unstroked: f32,
    /// Seconds since each of the last clicks.
    clicks: VecDeque<f32>,
}

impl Pet {
    /// The pet `id` of the release in `folder`, `size` logical pixels tall,
    /// standing by the right end of `area`'s floor.
    pub fn load(folder: &Path, id: PetId, size: u32, area: Area) -> Result<Self> {
        let character = Manifest::character(folder, id)?;
        let data = SkeletonData::from_skel_bytes(&fs_err::read(folder.join(&character.skeleton))?)
            .with_context(|| format!("{id:?}'s skeleton doesn't read"))?;
        for clip in character.clips() {
            ensure!(
                data.find_animation(clip).is_some(),
                "{id:?} has no clip {clip}"
            );
        }
        let mut pages = folder.join(&character.atlas);
        let atlas = Atlas::parse(&fs_err::read_to_string(&pages)?)
            .with_context(|| format!("{id:?}'s atlas doesn't read"))?;
        pages.pop();

        let mut state = AnimationStateData::new(data.clone());
        state.set_default_mix(0.1)?;
        let size = f64::from(size);
        let from_right = 0.75 * size * area.scale;
        let mut pet = Self {
            atlas,
            pages,
            skeleton: Skeleton::new(data),
            state: AnimationState::new(state),
            renderer: SkeletonRenderer::new(),
            draws: DrawList::new(),
            events: Vec::new(),
            extent: Rect::ZERO,
            size,
            scale: size / HEIGHT * area.scale,
            feet: Point::new(area.rect.x1 - from_right, area.rect.y1),
            face: 1.0,
            look: Vec2::ZERO,
            doing: Doing::Rest,
            clip: String::new(),
            ended: false,
            left: 0.0,
            mood: Mood::Free,
            reaction: None,
            quiet: 0.0,
            pointer: None,
            pressed: None,
            stroked: 0.0,
            unstroked: 0.0,
            clicks: VecDeque::new(),
            character,
        };
        pet.extent = pet.measure()?;
        pet.act(pet.character.events.greeting.clone(), 6.0);
        Ok(pet)
    }

    /// Whether she moves across the desktop, which a slow redraw shows.
    pub fn moves(&self) -> bool {
        !matches!(self.doing, Doing::Rest | Doing::Act)
    }

    pub fn resize(&mut self, size: u32) {
        self.size = f64::from(size);
    }

    /// What Koharu is busy with now. She turns to it at her clip's end.
    pub fn set_mood(&mut self, mood: Mood) {
        if self.mood != mood {
            self.mood = mood;
            self.quiet = 0.0;
            self.left = 0.0;
        }
    }

    /// Shows `reaction` once her clip ends.
    pub fn react(&mut self, reaction: Reaction) {
        self.reaction = Some(reaction);
        self.quiet = 0.0;
    }

    /// The pointer pressed her at `at`.
    pub fn press(&mut self, at: Point) {
        self.pressed = Some(at);
    }

    /// The pointer let go: she falls when it held her, and was clicked
    /// otherwise.
    pub fn release(&mut self) {
        if self.pressed.take().is_none() {
            return;
        }
        match self.doing {
            Doing::Held => self.doing = Doing::Fall { speed: 0.0 },
            Doing::Fall { .. } => {}
            _ => self.click(),
        }
    }

    /// Moves her on by `seconds`, with the pointer where it is now, if the
    /// system tells.
    pub fn tick(&mut self, seconds: f32, pointer: Option<Point>, areas: &[Area]) -> Result<()> {
        let Some(area) = self.area(areas) else {
            return Ok(());
        };
        self.scale = self.size / HEIGHT * area.scale;
        self.left -= seconds;
        self.quiet += seconds;
        self.unstroked += seconds;
        for age in &mut self.clicks {
            *age += seconds;
        }
        self.point(pointer, area);
        self.go(seconds, area);
        if self.ended {
            self.next(area);
        }
        self.turn_head(seconds);
        self.animate(seconds)
    }

    /// Her picture's place on the desktop, in whole pixels: what her clips
    /// cover, whichever way she faces. Its size follows only her scale.
    pub(crate) fn frame(&self) -> Rect {
        let half = self.extent.x0.abs().max(self.extent.x1.abs()) * self.scale;
        let above = self.extent.y1 * self.scale;
        // A pixel more holds the fraction her place leaves.
        let size =
            Size::new(half * 2.0, self.extent.height() * self.scale).ceil() + Size::new(1.0, 1.0);
        Rect::from_origin_size((self.feet - Vec2::new(half, above)).floor(), size)
    }

    /// The part of her frame she covers now, in whole pixels.
    pub(crate) fn covers(&self) -> Rect {
        let frame = self.frame();
        covers(&self.draws)
            .map(|covers| Rect::new(covers.x0, -covers.y1, covers.x1, -covers.y0))
            .map(|covers| covers.expand().intersect(frame))
            .filter(|covers| !covers.is_zero_area())
            .unwrap_or(Rect::from_origin_size(frame.origin(), (1.0, 1.0)))
    }

    /// The screen she's on, by her middle or the pointer holding her, or the
    /// nearest one once that screen is gone.
    fn area(&self, areas: &[Area]) -> Option<Area> {
        let at = match (self.doing, self.pointer) {
            (Doing::Held, Some(pointer)) => pointer,
            _ => self.feet - Vec2::new(0.0, HEIGHT / 2.0 * self.scale),
        };
        let away = |area: &Area| {
            let nearest = Point::new(
                at.x.clamp(area.rect.x0, area.rect.x1),
                at.y.clamp(area.rect.y0, area.rect.y1),
            );
            nearest.distance_squared(at)
        };
        areas
            .iter()
            .copied()
            .min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// Follows the pointer: a press that moves picks her up, and rubbing her
    /// head pats her.
    fn point(&mut self, pointer: Option<Point>, area: Area) {
        let before = std::mem::replace(&mut self.pointer, pointer);
        let Some(at) = pointer else { return };
        if let Some(pressed) = self.pressed {
            if self.doing != Doing::Held && pressed.distance(at) > DRAG * area.scale {
                self.doing = Doing::Held;
                self.quiet = 0.0;
                self.play(self.character.events.pickup.clone());
            }
            return;
        }
        let from = (at - self.feet) / self.scale;
        let head = from.x.abs() < REACH && (-HEIGHT..-HEIGHT / 2.0).contains(&from.y);
        let rubs = before.map_or(0.0, |before| (at.x - before.x).abs() / self.scale);
        if head && rubs > 0.0 {
            self.stroked += rubs;
            self.unstroked = 0.0;
            if self.stroked > PAT
                && matches!(self.doing, Doing::Rest | Doing::Act | Doing::Walk { .. })
            {
                self.doing = Doing::Pat;
                self.quiet = 0.0;
                self.play(self.character.events.hover.clone());
            }
        }
        if self.unstroked > PAT_ENDS {
            self.stroked = 0.0;
        }
    }

    /// Moves her across the desktop.
    fn go(&mut self, seconds: f32, area: Area) {
        let floor = area.rect.y1;
        let seconds = f64::from(seconds);
        match self.doing {
            Doing::Held => {
                if let Some(at) = self.pointer {
                    let (x, y) = self.character.grip;
                    self.feet.x = at.x - x * self.scale * self.face;
                    self.feet.y = (at.y + y * self.scale).min(floor);
                }
            }
            Doing::Fall { speed } => {
                let speed = speed + GRAVITY * self.scale * seconds;
                self.feet.y += speed * seconds;
                self.doing = Doing::Fall { speed };
                if self.feet.y >= floor {
                    self.feet.y = floor;
                    self.act(self.character.events.drop.clone(), 9.0);
                }
            }
            // The floor went down, as when the taskbar hides.
            _ if self.feet.y < floor - 1.0 => self.doing = Doing::Fall { speed: 0.0 },
            _ => self.feet.y = floor,
        }
        if let Doing::Walk { to } = self.doing {
            let speed = self.character.walk.units_per_second * self.scale;
            self.feet.x -= self.face * speed * seconds;
            if (to - self.feet.x) * self.face >= 0.0 {
                self.rest();
            }
        }
        if self.doing == Doing::Pat && self.unstroked > PAT_ENDS {
            self.rest();
        }
        if self.doing != Doing::Held {
            let edge = (REACH * self.scale).min(area.rect.width() / 2.0);
            self.feet.x = self.feet.x.clamp(area.rect.x0 + edge, area.rect.x1 - edge);
        }
    }

    /// What comes at a clip's end.
    fn next(&mut self, area: Area) {
        if matches!(self.doing, Doing::Pat | Doing::Held | Doing::Fall { .. }) {
            return;
        }
        if let Some(reaction) = self.reaction.take() {
            let events = &self.character.events;
            let clip = match reaction {
                Reaction::Done => &events.done,
                Reaction::Failed => &events.failed,
            };
            self.act(clip.clone(), 6.0);
        } else if self.doing == Doing::Act && self.character.once.contains(&self.clip) {
            self.rest();
        } else if self.left <= 0.0 {
            match (self.doing, self.calling()) {
                (Doing::Rest, Some(clip)) if clip == self.clip => {}
                (Doing::Rest, None) if self.clip == self.character.idle => self.wander(area),
                (Doing::Walk { .. }, None) => {}
                _ => self.rest(),
            }
        }
    }

    /// The clip the mood calls for, or sleep after a long quiet.
    fn calling(&self) -> Option<&str> {
        let events = &self.character.events;
        match self.mood {
            Mood::Translating => Some(&events.translating),
            Mood::Cleaning => Some(&events.cleaning),
            Mood::Waiting => Some(&events.waiting),
            Mood::Free if self.quiet > SLEEPY => Some(&events.asleep),
            Mood::Free => None,
        }
    }

    fn rest(&mut self) {
        self.doing = Doing::Rest;
        match self.calling().map(str::to_owned) {
            Some(clip) => {
                self.left = 0.0;
                self.play(clip);
            }
            None => {
                self.left = 3.0 + fastrand::f32() * 8.0;
                self.play(self.character.idle.clone());
            }
        }
    }

    fn act(&mut self, clip: String, seconds: f32) {
        self.doing = Doing::Act;
        self.left = seconds;
        self.play(clip);
    }

    /// Something of her own, by its weight.
    fn wander(&mut self, area: Area) {
        let ambient = &self.character.ambient;
        let mut pick = fastrand::u32(..ambient.values().sum::<u32>().max(1));
        let clip = ambient
            .iter()
            .find(|&(_, &weight)| {
                let picked = pick < weight;
                pick = pick.saturating_sub(weight);
                picked
            })
            .map_or(&self.character.idle, |(clip, _)| clip)
            .clone();
        if clip == self.character.walk.clip {
            // A few steps, away from an edge she's near.
            let far = (1.0 + fastrand::f64() * 3.0) * HEIGHT * self.scale;
            let edge = REACH * self.scale;
            let (left, right) = (
                self.feet.x - far > area.rect.x0 + edge,
                self.feet.x + far < area.rect.x1 - edge,
            );
            self.face = match (left, right) {
                (true, false) => 1.0,
                (false, true) => -1.0,
                (false, false) => return self.rest(),
                (true, true) if fastrand::bool() => 1.0,
                (true, true) => -1.0,
            };
            self.doing = Doing::Walk {
                to: self.feet.x - self.face * far,
            };
        } else {
            self.left = 4.0 + fastrand::f32() * 4.0;
        }
        self.play(clip);
    }

    fn click(&mut self) {
        let asleep = self.clip == self.character.events.asleep;
        self.quiet = 0.0;
        self.clicks.push_back(0.0);
        while self.clicks.front().is_some_and(|&age| age > CLICKS.0) {
            self.clicks.pop_front();
        }
        let events = &self.character.events;
        if self.clip == events.clicked_too_much {
            return;
        }
        let (clip, seconds) = if self.clicks.len() > CLICKS.1 {
            self.clicks.clear();
            (&events.clicked_too_much, 4.0)
        } else if let Some(woken) = &events.woken_up
            && asleep
        {
            (woken, 6.0)
        } else if let Some(caught) = &events.click_while_reading
            && self.clip == READING
        {
            (caught, 3.2)
        } else {
            (&events.click, 3.2)
        };
        self.act(clip.clone(), seconds);
    }

    fn play(&mut self, clip: String) {
        let drawing = &self.character.drawing;
        let swaps = drawing.get(&self.clip) != drawing.get(&clip);
        let looped = !self.character.once.contains(&clip);
        // `load` checked every clip, and `swap` with them.
        let played = self.state.set_animation(0, &clip, looped).and_then(|_| {
            if swaps {
                self.state.set_animation(1, "swap", false)?;
            }
            Ok(())
        });
        debug_assert!(played.is_ok(), "{clip} doesn't play");
        self.clip = clip;
        self.ended = false;
    }

    /// Turns her head toward the pointer while she rests with nothing to do.
    fn turn_head(&mut self, seconds: f32) {
        let to = match self.pointer {
            Some(at) if self.doing == Doing::Rest && self.calling().is_none() => {
                let head = self.feet - Vec2::new(0.0, 620.0 * self.scale);
                let away = (at - head) / self.scale;
                Vec2::new(
                    (away.x / 10.4).clamp(-100.0, 100.0) * self.face,
                    (-away.y / 8.7).clamp(-100.0, 100.0),
                )
            }
            _ => Vec2::ZERO,
        };
        self.look += (to - self.look) * f64::from(seconds * 6.0).min(1.0);
    }

    /// Poses her, and lists the triangles that draw her.
    fn animate(&mut self, seconds: f32) -> Result<()> {
        self.events.clear();
        self.state.update_with_events(seconds, &mut self.events);
        self.state
            .try_apply_with_events(&mut self.skeleton, &mut self.events)?;
        self.ended = self.events.iter().any(|record| {
            record.track_index == 0
                && record.animation_name() == self.clip
                && matches!(record.event, AnimationStateEvent::Complete)
        });
        if let Some(look) = self.skeleton.find_bone_mut("look") {
            look.pose_mut().x = self.look.x as f32;
            look.pose_mut().y = self.look.y as f32;
        }
        // The rig's y goes up.
        self.skeleton
            .set_position(self.feet.x as f32, -self.feet.y as f32);
        let scale = self.scale as f32;
        self.skeleton.set_scale(scale * self.face as f32, scale);
        self.skeleton.update(seconds);
        self.skeleton.update_world_transform(Physics::Update);
        self.renderer
            .render(&self.skeleton, Some(&self.atlas), &mut self.draws);
        ensure!(
            self.draws
                .draws
                .iter()
                .all(|draw| draw.blend == BlendMode::Normal && !draw.premultiplied_alpha),
            "she draws with a blend mode Koharu's pets don't use"
        );
        Ok(())
    }

    /// What her clips cover, in units, with a little room for the squash of
    /// `swap`, found by posing her through each.
    fn measure(&self) -> Result<Rect> {
        const STEP: f32 = 0.1;
        let data = self.skeleton.data_arc();
        let mut extent: Option<Rect> = None;
        let (mut renderer, mut draws) = (SkeletonRenderer::new(), DrawList::new());
        for clip in self.character.clips() {
            let mut skeleton = Skeleton::new(data.clone());
            let mut state = AnimationState::new(AnimationStateData::new(data.clone()));
            state.set_animation(0, clip, false)?;
            let duration = data
                .find_animation(clip)
                .map_or(0.0, |clip| clip.duration());
            for _ in 0..=(duration / STEP) as usize {
                state.try_apply(&mut skeleton)?;
                skeleton.update_world_transform(Physics::Pose);
                renderer.render(&skeleton, Some(&self.atlas), &mut draws);
                extent = extent
                    .into_iter()
                    .chain(covers(&draws))
                    .reduce(|a, b| a.union(b));
                state.update(STEP);
                skeleton.update(STEP);
            }
        }
        let extent = extent.context("her clips draw nothing")?;
        Ok(extent.inflate(extent.width() * 0.04, extent.height() * 0.04))
    }
}

/// What `draws` covers, y up.
fn covers(draws: &DrawList) -> Option<Rect> {
    draws
        .vertices
        .iter()
        .filter(|vertex| vertex.color[3] > 0.0)
        .map(|vertex| Point::new(vertex.position[0].into(), vertex.position[1].into()))
        .map(|at| Rect::from_points(at, at))
        .reduce(|a, b| a.union(b))
}

impl Character {
    /// Every clip she may play.
    fn clips(&self) -> impl Iterator<Item = &str> {
        let events = &self.events;
        [
            "swap",
            &self.idle,
            &self.walk.clip,
            &events.greeting,
            &events.hover,
            &events.pickup,
            &events.drop,
            &events.click,
            &events.clicked_too_much,
            &events.asleep,
            &events.translating,
            &events.cleaning,
            &events.waiting,
            &events.done,
            &events.failed,
        ]
        .into_iter()
        .chain(events.click_while_reading.as_deref())
        .chain(events.woken_up.as_deref())
        .chain(self.ambient.keys().map(String::as_str))
    }
}
