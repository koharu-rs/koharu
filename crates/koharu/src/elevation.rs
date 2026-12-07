//! Koharu never runs elevated. Started as administrator where it could run
//! without, as with Run as administrator or by an installer finishing an
//! update, it hands its launch to the desktop's Explorer, which starts it
//! again as the signed-in user, and ends. Chromium would otherwise end it to
//! relaunch it itself (`MaybeAutoDeElevate`, chrome/app/chrome_main_delegate.cc
//! at 156.0.8078.96), which CEF reports as a failed start and which puts
//! Chromium's switches among Koharu's arguments (chromiumembedded/cef#3960).

use std::os::windows::ffi::OsStrExt as _;

use windows::{
    Win32::{
        Foundation::HANDLE,
        Security::{
            GetTokenInformation, TOKEN_ELEVATION_TYPE, TOKEN_QUERY, TokenElevationType,
            TokenElevationTypeFull,
        },
        System::{
            Com::{
                CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize, IDispatch, IServiceProvider,
            },
            Environment::GetCommandLineW,
            Threading::{GetCurrentProcess, OpenProcessToken},
            Variant::VARIANT,
        },
        UI::{
            Shell::{
                CSIDL_DESKTOP, IShellBrowser, IShellDispatch2, IShellFolderViewDual, IShellWindows,
                SID_STopLevelBrowser, SVGIO_BACKGROUND, SWC_DESKTOP, SWFO_NEEDDISPATCH,
                ShellWindows,
            },
            WindowsAndMessaging::SW_SHOWDEFAULT,
        },
    },
    core::{BSTR, Interface as _, Owned},
};

/// The switch on the launch handed to Explorer, so it's never handed on
/// twice, as Chromium appends `--do-not-de-elevate` to its own.
pub const HANDED: &str = "--de-elevated";

/// Answers whether this process should end, as it runs elevated: it hands
/// its launch to Explorer, or, when it is a handed launch already or
/// Explorer can't take it, tells the user it can't run so.
pub fn hand_off(handed: bool) -> bool {
    if !elevated() {
        return false;
    }
    if handed || relaunch().is_err() {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Koharu can't run as administrator")
            .set_description("Open Koharu again normally, not as administrator.")
            .set_buttons(rfd::MessageButtons::Ok)
            .show();
    }
    true
}

/// Whether UAC gave this process its full token, which Chromium takes for
/// an elevation it can undo (`UserAccountIsUnnecessarilyElevated`,
/// base/win/win_util.cc at 156.0.8078.96). With UAC off, or as the built-in
/// Administrator, every process has the full token, and Koharu runs as
/// Chromium does.
fn elevated() -> bool {
    let mut elevation = TOKEN_ELEVATION_TYPE::default();
    let mut size = 0;
    // SAFETY: The token is this process's own, opened only to query it, and
    // `Owned` closes it; `elevation` is as long as the size given for it.
    unsafe {
        let mut token = Owned::new(HANDLE::default());
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut *token).is_ok()
            && GetTokenInformation(
                *token,
                TokenElevationType,
                Some((&raw mut elevation).cast()),
                size_of::<TOKEN_ELEVATION_TYPE>() as u32,
                &mut size,
            )
            .is_ok()
            && elevation == TokenElevationTypeFull
    }
}

/// Has the desktop's Explorer start this executable again, in this folder,
/// with this launch's arguments after `HANDED`: Chromium's
/// `RunDeElevatedNoWait` (base/win/elevation_util.cc at 156.0.8078.96).
/// Explorer starts it itself, so it carries none of what made this process
/// elevated, such as an installer's redirection trust
/// (tauri-apps/tauri#16642).
fn relaunch() -> windows::core::Result<()> {
    const QUOTE: u16 = b'"' as u16;
    let blank = |c: &u16| *c == u16::from(b' ') || *c == u16::from(b'\t');
    // The arguments as the command line has them, past the program, which
    // ends at its closing quote or first blank, as `CommandLineToArgvW`
    // reads it. SAFETY: The command line lives as long as the process.
    let line = unsafe { GetCommandLineW() };
    let line = unsafe { line.as_wide() };
    let rest = match line.split_first() {
        Some((&QUOTE, quoted)) => quoted
            .iter()
            .position(|&c| c == QUOTE)
            .map_or(&[][..], |end| &quoted[end + 1..]),
        _ => line
            .iter()
            .position(blank)
            .map_or(&[][..], |end| &line[end..]),
    };
    let mut arguments: Vec<u16> = HANDED.encode_utf16().collect();
    arguments.push(u16::from(b' '));
    arguments.extend(rest.iter().skip_while(|c| blank(c)));
    let program = std::env::current_exe()?;
    let folder = std::env::current_dir()?;
    let wide = |path: &std::path::Path| path.as_os_str().encode_wide().collect::<Vec<_>>();
    // SAFETY: COM is set up on this thread for the calls below and taken
    // down after; each interface is queried from the one before.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let launched = (|| {
            let shell: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
            let mut window = 0;
            let desktop = shell.FindWindowSW(
                &VARIANT::from(CSIDL_DESKTOP as i32),
                &VARIANT::default(),
                SWC_DESKTOP,
                &mut window,
                SWFO_NEEDDISPATCH,
            )?;
            let browser: IShellBrowser = desktop
                .cast::<IServiceProvider>()?
                .QueryService(&SID_STopLevelBrowser)?;
            let view = browser
                .QueryActiveShellView()?
                .GetItemObject::<IDispatch>(SVGIO_BACKGROUND)?
                .cast::<IShellFolderViewDual>()?;
            view.Application()?.cast::<IShellDispatch2>()?.ShellExecute(
                &BSTR::from_wide(&wide(&program)),
                &VARIANT::from(BSTR::from_wide(&arguments)),
                &VARIANT::from(BSTR::from_wide(&wide(&folder))),
                &VARIANT::default(),
                &VARIANT::from(SW_SHOWDEFAULT.0),
            )
        })();
        CoUninitialize();
        launched
    }
}
