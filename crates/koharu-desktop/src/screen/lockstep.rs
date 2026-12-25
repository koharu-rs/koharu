//! Keeps the canvas in step with the interface's frames. The interface asks
//! for the canvas's layout as its own changes, and CEF paints the frame with
//! that layout a frame or more later, so the window shows the canvas as
//! before until then: sooner, the window's black would show where the frame
//! before still leaves room for the canvas, and the reader's spread would
//! squeeze into the editor. CEF doesn't say which change a frame shows, so
//! it's the first frame to arrive after the asking; one the interface began
//! before, as an animation's, can still come first.

use koharu_canvas::{Canvas, Rect};

use super::Screen;

#[derive(Default)]
pub struct Lockstep {
    /// The page's frames CEF has painted, shown or not yet.
    arrived: u64,
    /// The frames that had arrived when the interface asked for a layout its
    /// frame shown doesn't have yet.
    asked: Option<u64>,
    /// The pages the interface asked to show that are on their way.
    showing: usize,
    /// The canvas as the window last showed it, and where, in physical
    /// pixels.
    shown: Option<(wgpu::Texture, Rect)>,
}

impl Lockstep {
    /// Numbers a frame CEF painted.
    pub fn arrive(&mut self) -> u64 {
        self.arrived += 1;
        self.arrived
    }

    /// The interface asked for another layout, which its next frame has.
    pub fn ask(&mut self) {
        self.asked.get_or_insert(self.arrived);
    }

    /// Whether the interface's frames wait: one with a new layout waits a
    /// moment for a page the interface asked to show with it, as a
    /// compositor waits for a surface it embeds, so the reader shows with
    /// its spread.
    pub fn holds(&self) -> bool {
        self.asked.is_some() && self.showing > 0
    }

    /// The interface's `frame`th frame shows, with any layout asked for
    /// before it.
    pub fn settle(&mut self, frame: u64) {
        self.asked.take_if(|after| frame > *after);
    }

    /// The canvas as the window shows it at `viewport`'s corner, in physical
    /// pixels: as before until the interface's frame lays it out anew. The
    /// project closes before the interface leaves it, so a closed project's
    /// page stays as long as the interface leaves it room.
    pub fn picture(
        &mut self,
        canvas: Option<&mut Canvas>,
        viewport: Rect,
    ) -> Option<(&wgpu::Texture, Rect)> {
        if self.asked.is_none() {
            if viewport.is_zero_area() {
                self.shown = None;
            } else if let Some(canvas) = canvas {
                if let Err(error) = canvas.draw() {
                    tracing::error!("failed to draw the canvas: {error:#}");
                }
                self.shown = canvas.texture().map(|texture| {
                    let size = (f64::from(texture.width()), f64::from(texture.height()));
                    (
                        texture.clone(),
                        Rect::from_origin_size(viewport.origin(), size),
                    )
                });
            }
        }
        self.shown.as_ref().map(|(texture, rect)| (texture, *rect))
    }

    /// Lets the canvas's picture go with the GPU it was on.
    pub fn lose(&mut self) {
        self.shown = None;
    }
}

/// A page the interface asked to show, on its way until this drops.
pub struct Showing(Screen);

impl Screen {
    /// Counts a page the interface asked to show as on its way, until the
    /// guard drops.
    pub fn showing(&self) -> Showing {
        self.change(|main| main.lockstep.showing += 1);
        Showing(self.clone())
    }
}

impl Drop for Showing {
    fn drop(&mut self) {
        self.0.change(|main| {
            main.lockstep.showing = main.lockstep.showing.saturating_sub(1);
        });
    }
}
