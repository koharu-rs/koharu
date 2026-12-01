//! Exporting a project's pages and reading the files back.

use std::io::Read as _;

use fs_err::File;
use koharu_export::{ExportFormat, ImageFormat, export};
use koharu_psd::Labels;
use koharu_renderer::{Gpu, Renderer};
use koharu_scene::{Created, Edit, PageId, Session};
use parking_lot::Mutex;
use serde_json::json;

/// One export writes at a time, and the tests run side by side.
static ONE: Mutex<()> = Mutex::new(());

/// A project of blank pages 10 pixels high, as wide as each of `widths`, in
/// that order; none without a GPU, which every export draws on.
fn project(widths: &[u32]) -> Option<(tempfile::TempDir, Mutex<Session>, Vec<PageId>)> {
    if let Err(error) = Gpu::get() {
        eprintln!("skipped without a GPU: {error}");
        return None;
    }
    let dir = tempfile::tempdir().expect("a folder");
    let mut session = Session::create(dir.path().join("test.khr"), koharu_scene::Meta::default())
        .expect("a project");
    let ops = widths.iter().enumerate().map(|(index, width)| {
        json!({"op": "add_page", "index": index, "size": {"width": width, "height": 10}})
    });
    let change = session
        .apply(Edit {
            label: "test".to_owned(),
            ops: serde_json::from_value(ops.collect()).expect("ops"),
        })
        .expect("pages");
    let pages = change.created.iter().map(|created| match created {
        Created::Page { id, .. } => *id,
        _ => panic!("{created:?}"),
    });
    let pages = pages.collect();
    Some((dir, Mutex::new(session), pages))
}

#[test]
fn chosen_pages_keep_their_numbers_in_the_project() {
    let _one = ONE.lock();
    let Some((dir, session, pages)) = project(&[10, 20, 30]) else {
        return;
    };
    let written = export(
        &session,
        &Renderer::new(),
        Some(&[pages[2], pages[0]]),
        ExportFormat::Images(ImageFormat::Png),
        dir.path(),
    )
    .expect("an export");
    assert_eq!(written, ["001.png", "003.png"]);
    let width = |name| image::open(dir.path().join(name)).expect("a PNG").width();
    assert_eq!((width("001.png"), width("003.png")), (10, 30));
    assert!(!dir.path().join("002.png").exists());
}

#[test]
fn a_cbz_holds_the_chosen_pages_under_their_numbers() {
    let _one = ONE.lock();
    let Some((dir, session, pages)) = project(&[10, 20, 30]) else {
        return;
    };
    let cbz = dir.path().join("pages.cbz");
    let written = export(
        &session,
        &Renderer::new(),
        Some(&pages[1..]),
        ExportFormat::Cbz(ImageFormat::Jpeg { quality: 90 }),
        &cbz,
    )
    .expect("an export");
    assert_eq!(written, ["pages.cbz"]);
    let mut archive = zip::ZipArchive::new(File::open(cbz).expect("a file")).expect("a CBZ");
    let pages: Vec<(String, u32)> = (0..archive.len())
        .map(|index| {
            let mut page = archive.by_index(index).expect("a page");
            let name = page.name().expect("a name").into_owned();
            let mut bytes = Vec::new();
            page.read_to_end(&mut bytes).expect("its bytes");
            let image = image::load_from_memory(&bytes).expect("a JPEG");
            (name, image.width())
        })
        .collect();
    assert_eq!(
        pages,
        [("002.jpg".to_owned(), 20), ("003.jpg".to_owned(), 30)]
    );
}

/// The files before the page that failed stay, so the failure names them.
#[test]
fn a_failure_tells_which_files_were_written_before_it() {
    let _one = ONE.lock();
    // A PSD holds at most 30,000 pixels on a side.
    let Some((dir, session, _)) = project(&[10, 30_001]) else {
        return;
    };
    let labels = Labels {
        background: "Background".to_owned(),
        cleanup: "Clean-up".to_owned(),
        outline: "Balloon outline".to_owned(),
    };
    let error = export(
        &session,
        &Renderer::new(),
        None,
        ExportFormat::Psd(labels),
        dir.path(),
    )
    .expect_err("a page too large for a PSD");
    assert_eq!(
        format!("{error:#}"),
        "wrote [\"001.psd\"], then failed on 002.psd: a 30001×10 page is larger than a PSD's 30000 pixels on a side"
    );
    assert!(dir.path().join("001.psd").exists());
}
