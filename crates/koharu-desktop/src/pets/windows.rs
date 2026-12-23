//! A pet's window on Windows: a layered one, which Windows blends by the
//! picture's own alpha and passes a click through wherever that is 0, so a
//! click hits what shows and nothing else [Layered Windows].
//!
//! [Layered Windows]: https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features#layered-windows

use std::{cell::RefCell, mem::replace, ptr::null_mut, slice};

use anyhow::{Context as _, Result, ensure};
use koharu_pets::Picture;
use kurbo::{Point, Rect, Size};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM},
        Graphics::Gdi::{
            AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
            CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP,
            HDC, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL, MonitorFromWindow, SelectObject,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Input::KeyboardAndMouse::{ReleaseCapture, SetCapture},
            Shell::{
                QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
                SHQueryUserNotificationState,
            },
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos,
                GetForegroundWindow, HWND_TOPMOST, IDC_ARROW, LoadCursorW, MSG,
                MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, PM_REMOVE, PeekMessageW,
                QS_ALLINPUT, RegisterClassW, SW_HIDE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
                SWP_SHOWWINDOW, SetWindowPos, ShowWindow, ULW_ALPHA, UPDATELAYEREDWINDOWINFO,
                UpdateLayeredWindowIndirect, WM_CAPTURECHANGED, WM_CLOSE, WM_LBUTTONDOWN,
                WM_LBUTTONUP, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
                WS_EX_TOPMOST, WS_POPUP,
            },
        },
    },
    core::{PCWSTR, w},
};

use super::Input;

/// The name of the window and of its class.
const NAME: PCWSTR = w!("Koharu pet");

thread_local! {
    /// Each time the left button went down on the thread's one window, or up
    /// after that, until [`Surface::input`] takes them.
    static PRESSES: RefCell<Vec<bool>> = const { RefCell::new(Vec::new()) };
}

/// Its window lives on the thread that opened it.
pub struct Surface {
    window: HWND,
    /// Holds the bitmap, once there's one.
    context: HDC,
    bitmap: Option<Bitmap>,
    shown: bool,
}

/// The pixels Windows takes the window's from.
struct Bitmap {
    handle: HBITMAP,
    pixels: *mut u8,
    size: Size,
    /// The part the last picture covers; the rest is clear.
    covered: Rect,
}

impl Surface {
    /// A window that stays hidden until the first picture.
    pub fn open() -> Result<Self> {
        // A tool window stays out of the taskbar and Alt+Tab, and one that
        // doesn't activate leaves the keyboard where it was as she's
        // clicked.
        let style = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
        // SAFETY: the class's handler is `handle`, and its names are static.
        // Registering it again, for the next pet, fails and changes nothing.
        let window = unsafe {
            let module = GetModuleHandleW(None)?.into();
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(handle),
                hInstance: module,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                lpszClassName: NAME,
                ..Default::default()
            });
            CreateWindowExW(
                style,
                NAME,
                NAME,
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(module),
                None,
            )
        }
        .context("Windows made no window")?;
        let surface = Self {
            window,
            // SAFETY: makes a context of the screen's kind, which `drop`
            // deletes.
            context: unsafe { CreateCompatibleDC(None) },
            bitmap: None,
            shown: false,
        };
        ensure!(
            !surface.context.is_invalid(),
            "Windows made no memory context"
        );
        Ok(surface)
    }

    /// Handles the thread's messages, and tells what the pointer did.
    pub fn input(&mut self) -> Input {
        // Windows counts a thread that only peeks, and finds nothing, as not
        // responding after five seconds, and puts a copy of the window without
        // its alpha in its place. One that waits for input, even for no time,
        // it doesn't.
        // SAFETY: waits for no handles, and not at all.
        unsafe { MsgWaitForMultipleObjectsEx(None, 0, QS_ALLINPUT, MWMO_INPUTAVAILABLE) };
        let mut message = MSG::default();
        // SAFETY: the messages are the thread's own, for its windows.
        while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
            // SAFETY: as above.
            unsafe { DispatchMessageW(&message) };
        }
        let mut at = POINT::default();
        // SAFETY: `at` outlives the call, which fails on a locked desktop.
        let pointer = unsafe { GetCursorPos(&mut at) }.is_ok();
        Input {
            pointer: pointer.then(|| Point::new(at.x.into(), at.y.into())),
            presses: PRESSES.take(),
        }
    }

    /// Whether an app fills the screen she's on, as a film or a game does,
    /// which hides the window: Windows keeps one that's always on top over
    /// those too. The next picture shows it again.
    pub fn covered(&mut self) -> bool {
        // SAFETY: the window is open, and the rest only reads.
        unsafe {
            let covered = SHQueryUserNotificationState().is_ok_and(|state| {
                matches!(
                    state,
                    QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE
                )
            }) && MonitorFromWindow(self.window, MONITOR_DEFAULTTONEAREST)
                == MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTONULL);
            if covered && self.shown {
                self.shown = false;
                let _ = ShowWindow(self.window, SW_HIDE);
            }
            covered
        }
    }

    /// Shows `picture` where it goes, moved and drawn in one step. The
    /// window is the picture's whole frame, so it and its bitmap keep their
    /// size as she moves.
    pub fn present(&mut self, picture: Picture) -> Result<()> {
        let size = picture.frame.size();
        let bitmap = match &mut self.bitmap {
            Some(bitmap) if bitmap.size == size => bitmap,
            last => {
                let bitmap = Bitmap::new(size)?;
                // SAFETY: the context lets go of the last bitmap, dropped
                // after.
                unsafe { SelectObject(self.context, bitmap.handle.into()) };
                last.insert(bitmap)
            }
        };
        let changed = bitmap.draw(&picture);
        let changed = RECT {
            left: changed.x0 as i32,
            top: changed.y0 as i32,
            right: changed.x1 as i32,
            bottom: changed.y1 as i32,
        };
        let place = POINT {
            x: picture.frame.x0 as i32,
            y: picture.frame.y0 as i32,
        };
        let size = SIZE {
            cx: size.width as i32,
            cy: size.height as i32,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            SourceConstantAlpha: u8::MAX,
            AlphaFormat: AC_SRC_ALPHA as u8,
            ..Default::default()
        };
        let update = UPDATELAYEREDWINDOWINFO {
            cbSize: size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
            pptDst: &place,
            psize: &size,
            hdcSrc: self.context,
            pptSrc: &POINT::default(),
            pblend: &blend,
            dwFlags: ULW_ALPHA,
            prcDirty: &changed,
            ..Default::default()
        };
        // SAFETY: the window and the context are open, and what's pointed to
        // outlives the call.
        unsafe {
            UpdateLayeredWindowIndirect(self.window, &update)
                .ok()
                .context("Windows didn't take the picture")?;
            if !self.shown {
                // On top again, as a full-screen app may have gone over it.
                SetWindowPos(
                    self.window,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
                )?;
                self.shown = true;
            }
        }
        Ok(())
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: nothing uses either again; the bitmap goes after them.
        unsafe {
            let _ = DestroyWindow(self.window);
            let _ = DeleteDC(self.context);
        }
    }
}

/// A pet's window's messages. The press captures the pointer, so its release
/// comes here from wherever it carried her, and losing it is one too.
extern "system" fn handle(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let press = |down| PRESSES.with_borrow_mut(|presses| presses.push(down));
    match message {
        WM_LBUTTONDOWN => {
            press(true);
            // SAFETY: the window is this thread's.
            unsafe { SetCapture(window) };
        }
        WM_LBUTTONUP => {
            // SAFETY: sends the message below, if the window captured it.
            let _ = unsafe { ReleaseCapture() };
        }
        WM_CAPTURECHANGED => press(false),
        // What ends an app closes each of its windows, and she goes with the
        // main one.
        WM_CLOSE => {}
        // SAFETY: passes on what came.
        _ => return unsafe { DefWindowProcW(window, message, w, l) },
    }
    LRESULT(0)
}

impl Bitmap {
    /// A clear one.
    fn new(size: Size) -> Result<Self> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size.width as i32,
                // Negative, as the picture's first row is its top one.
                biHeight: -(size.height as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = null_mut();
        // SAFETY: `info` describes a 32-bit bitmap, which has no palette.
        let handle = unsafe { CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut pixels, None, 0) }
            .context("Windows made no bitmap")?;
        Ok(Self {
            handle,
            pixels: pixels.cast(),
            size,
            covered: Rect::ZERO,
        })
    }

    /// Draws `picture` in place of the last one, and answers the part that
    /// changed.
    fn draw(&mut self, picture: &Picture) -> Rect {
        let row = self.size.width as usize * 4;
        // SAFETY: the bitmap holds four bytes to a pixel, and Windows reads
        // them only while it's handed the context.
        let pixels =
            unsafe { slice::from_raw_parts_mut(self.pixels, row * self.size.height as usize) };
        let bytes = |covered: Rect| covered.x0 as usize * 4..covered.x1 as usize * 4;
        for line in pixels
            .chunks_exact_mut(row)
            .take(self.covered.y1 as usize)
            .skip(self.covered.y0 as usize)
        {
            line[bytes(self.covered)].fill(0);
        }
        for (line, drawn) in pixels
            .chunks_exact_mut(row)
            .skip(picture.covered.y0 as usize)
            .zip(picture.rows())
        {
            line[bytes(picture.covered)].copy_from_slice(drawn);
        }
        replace(&mut self.covered, picture.covered).union(picture.covered)
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        // SAFETY: no context holds it by now.
        let _ = unsafe { DeleteObject(self.handle.into()) };
    }
}
