//! The desktop pet, in a small window of her own that floats over every app.
//! One thread moves, draws, and shows her, apart from the main one, which the
//! interface keeps busy. The window is the system's own rather than the
//! runtime's, which gives each of its windows a place for a page: on Linux,
//! one no pet shows through.

#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(target_os = "linux", path = "x11.rs")]
#[cfg_attr(target_os = "macos", path = "macos.rs")]
mod surface;

use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{
        OnceLock,
        mpsc::{Receiver, Sender, channel},
    },
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context as _, Result};
use koharu_pets::{Area, Mood, Painter, Pet, PetId, PetsConfig, Reaction};
use koharu_pipeline::{Event, Outcome, RunId, Stage};
use koharu_runtime::{State, Transfer};
use kurbo::{Point, Rect};
use tauri::{AppHandle, Manager as _, Monitor};
use tauri_runtime_cef::CefRuntime;

use self::surface::Surface;

/// Frames a second while the pet moves across the desktop, and while she
/// stays where she is.
const MOVING: u32 = 60;
const STAYING: u32 = 30;
/// How often the screens are read again.
const LOOK: Duration = Duration::from_secs(1);
/// How long a run takes before its end is worth a cheer: a brush stroke's is
/// over at once.
const LONG: Duration = Duration::from_secs(5);

/// The pet as other threads reach her. Before the app starts, as in tests,
/// there is none, and what she's told goes nowhere.
#[derive(Default)]
pub struct Pets(OnceLock<Sender<Message>>);

enum Message {
    /// The pet the user wants out, or `None` for none.
    Keep(Option<PetsConfig>),
    /// The screens as they are now, the primary one first.
    Screens(Vec<Area>),
    /// An event of the pipeline's, or `None` after some were lost.
    Run(Option<Event>),
    Download(Transfer),
}

/// What the pointer did, as the pet's window tells it.
#[derive(Default)]
struct Input {
    /// Where it is on the desktop, if the system says.
    pointer: Option<Point>,
    /// Each time its left button went down on her, or up after that.
    presses: Vec<bool>,
}

impl Pets {
    /// Starts the thread that keeps her, with the pet the settings say.
    pub fn start(&self, handle: AppHandle<CefRuntime>) -> Result<()> {
        let (sender, messages) = channel();
        let _ = self.0.set(sender.clone());
        thread::Builder::new()
            .name("pets".into())
            .spawn(move || Keeper::new(handle, sender).run(&messages))?;
        self.keep(koharu_config::get()?);
        Ok(())
    }

    fn tell(&self, message: Message) {
        if let Some(sender) = self.0.get() {
            let _ = sender.send(message);
        }
    }

    pub fn keep(&self, config: PetsConfig) {
        self.tell(Message::Keep(config.enabled.then_some(config)));
    }

    /// Sends her home, before the app ends.
    pub fn leave(&self) {
        self.tell(Message::Keep(None));
    }

    /// What a run did, or `None` after its listener missed some of it.
    pub fn run(&self, event: Option<Event>) {
        self.tell(Message::Run(event));
    }

    pub fn download(&self, transfer: Transfer) {
        self.tell(Message::Download(transfer));
    }
}

/// What the pets' thread holds.
///
/// On Windows it must not wait for the main thread, which may itself wait for
/// this one: a message the main thread sends the pet's window is answered
/// here.
///
/// What fails here is logged as a warning: an error is reported as a bug, and
/// a pet who can't be downloaded or drawn for now isn't one.
struct Keeper {
    handle: AppHandle<CefRuntime>,
    /// For what the main thread answers.
    sender: Sender<Message>,
    /// The pet to let out once the screens are known.
    wanted: Option<PetsConfig>,
    out: Option<Out>,
    areas: Vec<Area>,
    runs: BTreeMap<RunId, Run>,
    downloads: BTreeSet<u64>,
}

/// The pet who is out.
struct Out {
    id: PetId,
    surface: Surface,
    pet: Pet,
    /// Gone after the GPU failed it, until the next look around.
    painter: Option<Painter>,
    /// Whether a full-screen app covers her, so there's nothing to draw.
    covered: bool,
}

struct Run {
    began: Instant,
    stage: Option<Stage>,
    failed: bool,
}

impl Keeper {
    fn new(handle: AppHandle<CefRuntime>, sender: Sender<Message>) -> Self {
        Self {
            handle,
            sender,
            wanted: None,
            out: None,
            areas: Vec::new(),
            runs: BTreeMap::new(),
            downloads: BTreeSet::new(),
        }
    }

    fn run(mut self, messages: &Receiver<Message>) {
        let mut last = Instant::now();
        let mut looked = None;
        loop {
            // Nothing runs while no pet is out.
            if self.out.is_none() {
                let Ok(message) = messages.recv() else { return };
                self.hear(message);
                last = Instant::now();
                continue;
            }
            for message in messages.try_iter() {
                self.hear(message);
            }
            if looked.is_none_or(|looked: Instant| looked.elapsed() > LOOK) {
                looked = Some(Instant::now());
                self.look();
            }
            // A pause, as while the computer slept, isn't time she lived.
            let seconds = last.elapsed().as_secs_f32().min(0.1);
            last = Instant::now();
            self.tick(seconds);
            let rate = match self.out.as_ref().is_some_and(|out| out.pet.moves()) {
                true => MOVING,
                false => STAYING,
            };
            thread::sleep((Duration::from_secs(1) / rate).saturating_sub(last.elapsed()));
        }
    }

    fn hear(&mut self, message: Message) {
        match message {
            Message::Keep(wanted) => match (&mut self.out, wanted) {
                (Some(out), Some(config)) if out.id == config.pet => out.pet.resize(config.size),
                (_, wanted) => {
                    self.out = None;
                    self.wanted = wanted;
                    if self.wanted.is_some() {
                        self.ask_screens();
                    }
                }
            },
            Message::Screens(areas) => {
                self.areas = areas;
                if let Some(config) = self.wanted.take() {
                    self.out = self
                        .let_out(&config)
                        .inspect_err(|error| {
                            tracing::warn!("the pet {:?} didn't come out: {error:#}", config.pet)
                        })
                        .ok();
                }
            }
            Message::Run(event) => self.follow(event),
            Message::Download(Transfer { id, state, .. }) => {
                match state {
                    State::Running => self.downloads.insert(id),
                    State::Finished | State::Failed(_) => self.downloads.remove(&id),
                };
            }
        }
    }

    fn let_out(&self, config: &PetsConfig) -> Result<Out> {
        let folder = tauri::async_runtime::block_on(koharu_runtime::pets::download())?;
        let area = *self.areas.first().context("there's no screen")?;
        let pet = Pet::load(&folder, config.pet, config.size, area)?;
        Ok(Out {
            id: config.pet,
            surface: Surface::open()?,
            painter: Some(Painter::new(&pet)?),
            pet,
            covered: false,
        })
    }

    /// Asks for the screens again and whether a full-screen app covers the
    /// pet, and gives her a new painter if hers failed.
    fn look(&mut self) {
        self.ask_screens();
        let Some(out) = &mut self.out else { return };
        out.covered = out.surface.covered();
        if out.painter.is_none() {
            out.painter = Painter::new(&out.pet)
                .inspect_err(|error| {
                    tracing::warn!("the pet {:?} has no painter: {error:#}", out.id)
                })
                .ok();
        }
    }

    /// Has the main thread, which alone may read the screens, send them.
    fn ask_screens(&self) {
        let (handle, sender) = (self.handle.clone(), self.sender.clone());
        let _ = self.handle.run_on_main_thread(move || {
            let primary = handle.primary_monitor().ok().flatten();
            let screens = handle.available_monitors().unwrap_or_default();
            let areas = primary.iter().chain(&screens).map(area).collect();
            let _ = sender.send(Message::Screens(areas));
        });
    }

    /// Moves the pet on, shows the picture the GPU finished, and starts the
    /// next one.
    fn tick(&mut self, seconds: f32) {
        let mood = self.mood();
        let Some(out) = &mut self.out else { return };
        out.pet.set_mood(mood);
        if let Err(error) = out.tick(seconds, &self.areas) {
            tracing::warn!("the pet {:?} wasn't drawn: {error:#}", out.id);
            out.painter = None;
        }
    }

    /// Follows the pipeline's runs, and has the pet show how each ended.
    fn follow(&mut self, event: Option<Event>) {
        match event {
            // The end of a run may be among what was lost.
            None => self.runs.clear(),
            Some(Event::Queued { run, .. }) => {
                let began = Run {
                    began: Instant::now(),
                    stage: None,
                    failed: false,
                };
                self.runs.insert(run, began);
            }
            Some(Event::Started { run, stage, .. }) => {
                if let Some(run) = self.runs.get_mut(&run) {
                    run.stage = Some(stage);
                }
            }
            Some(Event::Finished { .. }) => {}
            Some(Event::Failed { run, .. }) => {
                if let Some(run) = self.runs.get_mut(&run) {
                    run.failed = true;
                }
            }
            Some(Event::Ended { run, outcome }) => {
                let Some(run) = self.runs.remove(&run) else {
                    return;
                };
                let reaction = match outcome {
                    Outcome::Stopped => return,
                    Outcome::Failed { .. } => Reaction::Failed,
                    Outcome::Done if run.failed => Reaction::Failed,
                    Outcome::Done if run.began.elapsed() < LONG => return,
                    Outcome::Done => Reaction::Done,
                };
                if let Some(out) = &mut self.out {
                    out.pet.react(reaction);
                }
            }
        }
    }

    /// What Koharu is busy with: the newest run's stage, or else a download.
    fn mood(&self) -> Mood {
        match self.runs.values().rev().find_map(|run| run.stage) {
            Some(Stage::Inpaint) => Mood::Cleaning,
            Some(Stage::Detect | Stage::Recognize | Stage::Translate) => Mood::Translating,
            None if self.downloads.is_empty() => Mood::Free,
            None => Mood::Waiting,
        }
    }
}

impl Out {
    fn tick(&mut self, seconds: f32, areas: &[Area]) -> Result<()> {
        let input = self.surface.input();
        for down in input.presses {
            match input.pointer {
                Some(at) if down => self.pet.press(at),
                _ => self.pet.release(),
            }
        }
        self.pet.tick(seconds, input.pointer, areas)?;
        let Some(painter) = &mut self.painter else {
            return Ok(());
        };
        let picture = painter.take()?;
        if self.covered {
            return Ok(());
        }
        if let Some(picture) = picture {
            self.surface.present(picture)?;
        }
        painter.paint(&self.pet)
    }
}

/// Where a pet can stand on `screen`.
fn area(screen: &Monitor) -> Area {
    #[cfg(target_os = "macos")]
    let scale = surface::SCALE;
    #[cfg(not(target_os = "macos"))]
    let scale = screen.scale_factor();
    let area = screen.work_area();
    let rect = Rect::from_origin_size(
        (f64::from(area.position.x), f64::from(area.position.y)),
        (f64::from(area.size.width), f64::from(area.size.height)),
    );
    Area {
        rect: rect.scale_from_origin(scale / screen.scale_factor()),
        scale,
    }
}
