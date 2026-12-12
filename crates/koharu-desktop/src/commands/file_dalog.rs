use tauri::Window;
use tauri_runtime_cef::CefRuntime;

pub(crate) fn file_dialog(window: &Window<CefRuntime>) -> rfd::AsyncFileDialog {
    let dialog = rfd::AsyncFileDialog::new();

    #[cfg(target_os = "linux")]
    {
        let is_niri = std::env::var("XDG_CURRENT_DESKTOP")
            .unwrap_or_default()
            .split(':')
            .any(|desktop| desktop.eq_ignore_ascii_case("niri"));

        // Work around Nautilus 51 crashing when associating
        // an X11 parent with a Wayland file chooser.
        // https://github.com/niri-wm/niri/issues/4691
        if is_niri {
            return dialog;
        }
    }

    dialog.set_parent(window)
}
