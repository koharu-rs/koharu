# koharu-desktop

Koharu's window and the commands its interface calls.

One window shows the page on a native canvas and the React interface over it.
The interface reads and edits the open project through the same protocol as
the agent, and everything that changes the project tells the window. Where it
follows an established product, it cites it; the links are under
[Sources](#sources).

## Goal

The canvas draws pages at display rate on the GPU, and the interface draws
everything else in a web view. Pages are large and drawn at every zoom, so they
draw on the process's one GPU, which exports draw with too, and the web view
only composites over them. Neither waits on the other, and both show the project as it is,
whoever changed it last: the user, a model's run, or an agent.

## 1. The window

| Part | Model | Cite |
|---|---|---|
| interface | the React interface renders off-screen in CEF, which hands over each paint's pixels and the rectangles that changed | a windowless CEF browser paints into a BGRA buffer, with the rectangles that need repainting [CEF render handler]; Electron renders a page off-screen on the same engine [Electron offscreen rendering] |
| canvas | `koharu-canvas` draws the page with the process's GPU | |
| frame | the canvas, then the interface over it, then the interface's popup, such as an open `<select>`, on the window's own surface; on X11, on a child window covering it that takes no input, since GTK draws its own window with OpenGL and NVIDIA's driver lets one graphics API at a time present to a window | Chromium presents Vulkan to a child window of its own, on its parent's depth and visual and resized with it [Chromium X11 Vulkan surface] |
| pointer | goes to the canvas where the interface painted nothing over it, and to the interface everywhere else; a trackpad pinch zooms the canvas under it and does nothing over the interface. A pen goes as a pen, with its pressure: its tip, its barrel button, and its eraser end are the left, right, and eraser buttons, and the interface, which hears a mouse, takes the eraser as the left; a pen's release lets go of whatever its press held | a pen's tip, barrel, and eraser buttons [Pointer Events] |
| keys | go to the side a press last landed on: after a press on the canvas, to the canvas first, and on to the interface when the canvas doesn't take the key; Tab passed on hands the keys back, as it moves the interface's focus. The input method's composition goes to the canvas while it types, its candidate window at the caret, and to the interface otherwise; the canvas's copy and paste go through the system clipboard, on one handle kept while Koharu runs, since X11 serves copied text from the app that copied it | Photoshop's document window takes the keys once clicked |
| G-SYNC | off for Koharu, by a profile that Koharu adds to NVIDIA's driver at launch unless it has one already, the user's or NVIDIA's. The window presents only what changed, and a display that follows those frames changes its refresh rate with each, which flickers on an OLED one | Paint.NET adds itself the same profile [Paint.NET driver profile] |

The page shows through wherever the interface's page is transparent, so the
interface lays out panels and leaves the middle empty, and the canvas never
needs to know where the panels are.

## 2. The pet

The pet of `koharu-pets` that the user picked lives on the desktop, over every
app, in a window of her own. One thread moves, draws, and shows her, so she
keeps going while the interface keeps the main thread busy. The window is the
system's own rather than Tauri's, whose runtime gives each a place for a page,
on Linux an opaque one. A click hits what shows of her and nothing else, and
never takes the keyboard from the app that has it.

| System | Window | Cite |
|---|---|---|
| Windows | a layered window, which passes a click through wherever the picture is clear. Its thread waits for its messages, if only for no time, as Windows puts a copy without alpha in place of a window whose thread doesn't. It hides while an app fills its screen | [Layered windows] |
| Linux | an X11 dock with an alpha channel, its input shape cut to the picture; where no compositor blends it, what shows is cut too. Window managers keep a dock over windows, under a full-screen one, and off the taskbar | [EWMH] |
| macOS | a panel that doesn't activate the app, taking the mouse only while the pointer is on the picture | [NSPanel style] |

## 3. One protocol

The interface edits the project the way the agent and an outside agent over MCP
do: with the scene's own queries and edits, its undo and redo, and its history.

- **Owners' types cross the boundary.** A model is `koharu-llm`'s, a run's event
  the pipeline's, the camera the canvas's, so there's no type of the desktop's
  own to keep in step with them. The interface's TypeScript is generated from
  the commands' Rust types, so the two can't drift.
- **An edit is one undo step**, labelled by a key the interface translates, so
  the History panel reads in the app's language.
- **Changes are told, not polled.** The open project tells every change,
  whichever writer made it, and the window redraws and tells the interface.
  It redraws only for a change it may show: one to a page it shows, or one
  that takes a page away.
- **Outside agents** reach the open project over MCP at `127.0.0.1:7878`, always
  on, with the same tools as the agent panel. The port is fixed so a client's
  settings stay valid from one launch to the next.

## 4. Projects

- **One folder** holds every project, one `.khr` file each, and the start view
  lists it. A project's name is its file's name, so a name that isn't a file
  name on every platform is refused rather than changed.
- **Where it lives.** A Windows release build keeps it in the folder Koharu is
  installed in, beside the model store, so it holds Koharu's program, models,
  and projects together; a per-user install goes to the user's own
  `AppData\Local` [Tauri installer]. Where the user can't write that folder,
  as in a per-machine install under Program Files, and on macOS and Linux,
  where it's read-only [Tauri app directories], it's the app's local data
  folder, as Clip Studio Paint keeps its user data in `AppData` wherever its
  program is installed [Clip Studio Paint user data]. That is a per-user
  install's folder too, and debug builds use it, so they share a per-user
  install's projects.
- **Import** makes a page of each image, of each image in a ZIP, CBZ, RAR, or
  CBR archive, and of each page of a PDF, in name order. AVIF and JPEG XL,
  which `image` can't decode, open through its decoding hooks, registered as
  the app starts, so every reader of a page opens them. Every page is drawn,
  read, and exported as sRGB, so an image whose file embeds a colour profile
  is converted from it, and one with none, or with one that isn't valid, is
  taken as sRGB, as a browser treats a tagged and an untagged image [CSS
  Color 4]. An AVIF's profile isn't read, since avif-parse doesn't give it.
- **Opening files.** A double-clicked `.khr` opens where it is, as Photoshop
  opens a document, and an image, CBZ, CBR, or PDF opened with Koharu
  imports, into the project named after it when none is open; one that fails
  shows only in the log. The installers make `.khr` Koharu's own and add
  Koharu to the others' Open With list, leaving their default app as it was.
- **Export** writes every page, or the selected ones, as PNG, JPEG, WebP,
  AVIF, JPEG XL, or PSD files in a folder, as a CBZ of images, or as a PDF. A
  page's file takes its number in the project whichever pages go with it, so
  one exported again replaces its own file. A PNG holds only the channels its
  page needs, gray or RGB when they hold it exactly; the other images take
  the quality the interface asks for, and JPEG XL's 100 is lossless, as
  `cjxl -q 100` is. A PDF's pages are lossless images at 300 DPI, which import renders PDFs
  at, so a page comes back with the same pixels. A page the project doesn't
  have fails an export before anything is written, a missing folder is made, a
  failed page names the files written before it, and an export asked for while
  another writes is refused, so two never write the same file.
- **The agent's import and export.** The app adds `import` and `export` to the
  agent's tools, so the in-app agent and MCP clients have them alike. Import
  adds files and folders as dropping them on the window does. Export writes to
  the absolute path it's told, and a CBZ or PDF only to a file of its own
  extension, so a model replaces no file of another kind.

## 5. Around the project

- **Preferences** are `config.toml`'s sections, each handed to the component
  that owns it when saved.
- **Typing** on the canvas commits before an export, and when the project
  closes, another opens, or Koharu quits, as leaving its page does.
- **Runs.** The pipeline's runs and the agent's run on the open project are told
  to the interface as they go; closing the project stops them.
- **One instance.** Opening Koharu again, or a file with it, brings its window
  forward with the file, and the window keeps its size, position, and
  maximized or full-screen state.
- **Debug builds** listen for the DevTools protocol on port 4000, which UI
  automation drives, in a browser profile of their own: the installed app pins
  remote debugging off in its profile on every launch.

## Sources

Read in November and December 2026.

- W3C: [Pointer Events], [CSS Color 4]
- Chromium Embedded Framework and Electron: [CEF render handler], [Electron
  offscreen rendering]
- Chromium: [Chromium X11 Vulkan surface]
- Tauri: [Tauri installer], [Tauri app directories]
- Clip Studio Paint: [Clip Studio Paint user data]
- Paint.NET: [Paint.NET driver profile]
- Windows, X11, and macOS: [Layered windows], [EWMH], [NSPanel style]

[Pointer Events]: https://www.w3.org/TR/pointerevents3/#the-button-property
[CSS Color 4]: https://www.w3.org/TR/css-color-4/#tagged-images
[CEF render handler]: https://github.com/chromiumembedded/cef/blob/14c5a089e8452874cb1a556dc3fde26ed2d87723/include/cef_render_handler.h#L132-L150
[Electron offscreen rendering]: https://github.com/electron/electron/blob/6d9ec3d7433a01587615a23881ed64ed94e1fa6d/docs/tutorial/offscreen-rendering.md
[Chromium X11 Vulkan surface]: https://chromium.googlesource.com/chromium/src/+/ef290da170d481d1ef1c9ca4e11d156cfaf09afe/gpu/vulkan/x/vulkan_surface_x11.cc#51
[Tauri installer]: https://github.com/tauri-apps/tauri/blob/17a527316d3aee46f7185c178d3b3122d8ebfd7b/crates/tauri-bundler/src/bundle/windows/nsis/installer.nsi#L546-L547
[Tauri app directories]: https://github.com/tauri-apps/tauri/blob/17a527316d3aee46f7185c178d3b3122d8ebfd7b/crates/tauri-utils/src/config.rs#L3617-L3637
[Clip Studio Paint user data]: https://support.clip-studio.com/en-us/faq/articles/20210039
[Paint.NET driver profile]: https://gist.github.com/rickbrew/10e5c0fa3593ceb6f03766914f43a0c6
[Layered windows]: https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features#layered-windows
[EWMH]: https://specifications.freedesktop.org/wm-spec/latest/
[NSPanel style]: https://developer.apple.com/documentation/appkit/nswindow/stylemask-swift.struct/nonactivatingpanel
