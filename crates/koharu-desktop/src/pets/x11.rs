//! A pet's window on X11, which Koharu runs on under Wayland too: one with an
//! alpha channel that the compositor blends, and an input shape cut to the
//! picture, so a click hits what shows and nothing else.
//!
//! The window is a dock, which window managers keep over other windows but
//! under a full-screen one, on every workspace, and out of the taskbar, never
//! focus, and leave where it puts itself.

use std::mem::replace;

use anyhow::{Context as _, Result};
use koharu_pets::Picture;
use kurbo::{Point, Rect, Size};
use x11rb::{
    NONE,
    connection::{Connection as _, RequestConnection as _},
    properties::{WmHints, WmSizeHints, WmSizeHintsSpecification},
    protocol::{
        Event,
        shape::{ConnectionExt as _, SK, SO},
        xproto::{
            AtomEnum, ClipOrdering, ColormapAlloc, ConfigureWindowAux, ConnectionExt as _,
            CreateGCAux, CreateWindowAux, EventMask, Gravity, ImageFormat, PropMode, Rectangle,
            VisualClass, WindowClass,
        },
    },
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

use super::Input;

x11rb::atom_manager! {
    Atoms: AtomsCookie {
        UTF8_STRING,
        _NET_WM_DESKTOP,
        _NET_WM_NAME,
        _NET_WM_WINDOW_TYPE,
        _NET_WM_WINDOW_TYPE_DOCK,
    }
}

/// The depth of a window with an alpha channel.
const DEPTH: u8 = 32;
const LEFT: u8 = 1;

pub struct Surface {
    /// The window's own connection, which the server destroys it with.
    connection: RustConnection,
    root: u32,
    window: u32,
    /// Fills with clear pixels.
    context: u32,
    /// What the shape cuts: where a click hits, or all that shows where no
    /// compositor blends the rest away.
    cuts: SK,
    /// Where the window is, once it's shown.
    frame: Option<Rect>,
    canvas: Option<Canvas>,
}

/// The pixels the window is copied from, so it never shows half a picture.
struct Canvas {
    pixmap: u32,
    size: Size,
    /// The part the last picture covers; the rest is clear.
    covered: Rect,
}

impl Surface {
    /// A window that stays hidden until the first picture.
    pub fn open() -> Result<Self> {
        let (connection, screen) = x11rb::connect(None).context("failed to connect to X")?;
        let atoms = Atoms::new(&connection)?.reply()?;
        let compositor = connection
            .intern_atom(false, format!("_NET_WM_CM_S{screen}").as_bytes())?
            .reply()?
            .atom;
        let blends = connection.get_selection_owner(compositor)?.reply()?.owner != NONE;
        let screen = &connection.setup().roots[screen];
        let root = screen.root;
        let visual = screen
            .allowed_depths
            .iter()
            .filter(|depth| depth.depth == DEPTH)
            .flat_map(|depth| &depth.visuals)
            .find(|visual| visual.class == VisualClass::TRUE_COLOR)
            .context("the X server has no windows with an alpha channel")?
            .visual_id;

        let colormap = connection.generate_id()?;
        connection.create_colormap(ColormapAlloc::NONE, colormap, root, visual)?;
        let window = connection.generate_id()?;
        connection
            .create_window(
                DEPTH,
                window,
                root,
                0,
                0,
                1,
                1,
                0,
                WindowClass::INPUT_OUTPUT,
                visual,
                // Without a gravity, a new size blanks it until the next picture.
                &CreateWindowAux::new()
                    .bit_gravity(Gravity::NORTH_WEST)
                    .background_pixel(0)
                    .border_pixel(0)
                    .colormap(colormap)
                    .event_mask(EventMask::BUTTON_PRESS | EventMask::BUTTON_RELEASE),
            )?
            .check()?;
        connection.change_property8(
            PropMode::REPLACE,
            window,
            atoms._NET_WM_NAME,
            atoms.UTF8_STRING,
            b"Koharu pet",
        )?;
        connection.change_property32(
            PropMode::REPLACE,
            window,
            atoms._NET_WM_WINDOW_TYPE,
            AtomEnum::ATOM,
            &[atoms._NET_WM_WINDOW_TYPE_DOCK],
        )?;
        // Every workspace.
        connection.change_property32(
            PropMode::REPLACE,
            window,
            atoms._NET_WM_DESKTOP,
            AtomEnum::CARDINAL,
            &[u32::MAX],
        )?;
        WmHints {
            input: Some(false),
            ..WmHints::new()
        }
        .set(&connection, window)?;
        WmSizeHints {
            position: Some((WmSizeHintsSpecification::UserSpecified, 0, 0)),
            ..WmSizeHints::new()
        }
        .set_normal_hints(&connection, window)?;
        let context = connection.generate_id()?;
        connection
            .create_gc(context, window, &CreateGCAux::new().foreground(0))?
            .check()?;
        Ok(Self {
            connection,
            root,
            window,
            context,
            cuts: if blends { SK::INPUT } else { SK::BOUNDING },
            frame: None,
            canvas: None,
        })
    }

    /// What the pointer did. X holds it for the window from a press to its
    /// release, so that comes here from wherever it carried her.
    pub fn input(&mut self) -> Input {
        let mut presses = Vec::new();
        while let Ok(Some(event)) = self.connection.poll_for_event() {
            match event {
                Event::ButtonPress(press) if press.detail == LEFT => presses.push(true),
                Event::ButtonRelease(release) if release.detail == LEFT => presses.push(false),
                _ => {}
            }
        }
        let pointer = self
            .connection
            .query_pointer(self.root)
            .ok()
            .and_then(|pointer| pointer.reply().ok())
            .map(|pointer| Point::new(pointer.root_x.into(), pointer.root_y.into()));
        Input { pointer, presses }
    }

    /// The window manager puts a full-screen app over her itself.
    pub fn covered(&mut self) -> bool {
        false
    }

    /// Shows `picture` where it goes.
    pub fn present(&mut self, picture: Picture) -> Result<()> {
        let connection = &self.connection;
        let size = picture.frame.size();
        let canvas = match &mut self.canvas {
            Some(canvas) if canvas.size == size => canvas,
            last => {
                if let Some(last) = last {
                    connection.free_pixmap(last.pixmap)?;
                }
                last.insert(Canvas::new(connection, self.window, size)?)
            }
        };
        canvas.draw(connection, self.context, &picture)?;
        if self.frame != Some(picture.frame) {
            let frame = ConfigureWindowAux::new()
                .x(picture.frame.x0 as i32)
                .y(picture.frame.y0 as i32)
                .width(size.width as u32)
                .height(size.height as u32);
            connection.configure_window(self.window, &frame)?;
        }
        connection.shape_rectangles(
            SO::SET,
            self.cuts,
            ClipOrdering::YX_BANDED,
            self.window,
            picture.covered.x0 as i16,
            picture.covered.y0 as i16,
            &shape(&picture),
        )?;
        if self.frame.replace(picture.frame).is_none() {
            connection.map_window(self.window)?;
        }
        // All of it, as X forgets what a window holds while it's hidden.
        connection.copy_area(
            canvas.pixmap,
            self.window,
            self.context,
            0,
            0,
            0,
            0,
            size.width as u16,
            size.height as u16,
        )?;
        connection.flush()?;
        Ok(())
    }
}

impl Canvas {
    /// One whose first picture clears all of it, as X leaves it unset.
    fn new(connection: &RustConnection, window: u32, size: Size) -> Result<Self> {
        let pixmap = connection.generate_id()?;
        let (width, height) = (size.width as u16, size.height as u16);
        connection.create_pixmap(DEPTH, pixmap, window, width, height)?;
        Ok(Self {
            pixmap,
            size,
            covered: size.to_rect(),
        })
    }

    /// Draws `picture` in place of the last one.
    fn draw(&mut self, connection: &RustConnection, context: u32, picture: &Picture) -> Result<()> {
        let covered = picture.covered;
        let last = replace(&mut self.covered, covered);
        let clear = Rectangle {
            x: last.x0 as i16,
            y: last.y0 as i16,
            width: last.width() as u16,
            height: last.height() as u16,
        };
        connection.poly_fill_rectangle(self.pixmap, context, &[clear])?;

        // As many rows as a request holds at a time, whose header is small.
        let row = covered.width() as usize * 4;
        let rows = (connection.maximum_request_bytes() - 64) / row;
        for (part, pixels) in picture.pixels.chunks(rows * row).enumerate() {
            connection.put_image(
                ImageFormat::Z_PIXMAP,
                self.pixmap,
                context,
                covered.width() as u16,
                (pixels.len() / row) as u16,
                covered.x0 as i16,
                (covered.y0 as usize + part * rows) as i16,
                0,
                DEPTH,
                pixels,
            )?;
        }
        Ok(())
    }
}

/// What `picture` draws on, by the runs of each row.
fn shape(picture: &Picture) -> Vec<Rectangle> {
    let mut shape = Vec::new();
    for (y, row) in picture.rows().enumerate() {
        let mut x = 0;
        for run in row
            .as_chunks::<4>()
            .0
            .chunk_by(|a, b| (a[3] > 0) == (b[3] > 0))
        {
            if run[0][3] > 0 {
                shape.push(Rectangle {
                    x,
                    y: y as i16,
                    width: run.len() as u16,
                    height: 1,
                });
            }
            x += run.len() as i16;
        }
    }
    shape
}
