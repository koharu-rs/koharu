//! Private cloud test entry point; the application does not register this as a desktop command.
#[path = "../../crates/koharu-desktop/src/commands/external_lettering.rs"]
mod external_lettering;

use std::{io, path::Path};

use external_lettering::{Area, recover};
#[path = "../../crates/koharu-desktop/src/commands/lettering_scene.rs"]
mod lettering_scene;
#[cfg(test)]
use image::RgbImage;
#[cfg(test)]
use image::RgbaImage;
use koharu_scene::{Content, Edit, Hash, Image, Meta, Op, Ref, Session, Transform};
use lettering_scene::{
    Result, encoded, export, import_edit, missed_regions, open_picture, print_coverage,
    recover_page, save_new,
};

fn run(args: &[String]) -> Result<()> {
    let [command, path, page, input, rest @ ..] = args else {
        return Err("usage: export COPY.khr PAGE_NUMBER OUT.png | preview COPY.khr PAGE_NUMBER RETURN.png CLEAN.png OUT.png | apply COPY.khr PAGE_NUMBER RETURN.png --confirmed-copy".into());
    };
    let mut session = Session::open(path, Meta::default())?;
    let index = page
        .parse::<usize>()?
        .checked_sub(1)
        .ok_or("page numbers start at one")?;
    let project = session.project();
    let page = project.pages().nth(index).ok_or("no such page")?;
    match (command.as_str(), rest) {
        ("export", []) => save_new(Path::new(input), export(&session, page.id)?),
        ("preview", [clean, output]) => {
            let clean = open_picture(Path::new(clean))?.into_rgba8();
            if clean.dimensions() != (page.size.width, page.size.height) {
                return Err("clean plate size differs from the selected page".into());
            }
            let (patches, n) = recover_page(&session, page.id, open_picture(Path::new(input))?)?;
            print_coverage(&patches, n);
            save_new(
                Path::new(output),
                lettering_scene::compose_preview(clean, &patches)?,
            )
        }
        ("apply", [confirmed]) if confirmed == "--confirmed-copy" => {
            let (patches, n) = recover_page(&session, page.id, open_picture(Path::new(input))?)?;
            print_coverage(&patches, n);
            let count = patches.len();
            let edit = import_edit(&session, page.id, patches)?;
            session.preview(&edit)?;
            session.apply(edit)?;
            println!("{count} image layers added.");
            Ok(())
        }
        _ => Err("unknown command or arguments; applying requires --confirmed-copy".into()),
    }
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    run(&args).map_err(|e| io::Error::other(e.to_string()).into())
}

#[cfg(test)]
mod scene_roundtrip_tests {
    use super::*;
    use image::{Rgb, Rgba};
    use koharu_scene::{
        Blend, Block, Layer, LayerId, Mask, Offset, Opacity, Projection, Raster, Rect, Uuid,
    };
    use lettering_scene::layer;

    fn part<T>(content: T) -> Layer<T> {
        Layer {
            id: LayerId(Uuid::now_v7()),
            name: String::new(),
            visible: true,
            locked: false,
            opacity: Opacity::OPAQUE,
            blend: Blend::Normal,
            attributes: Default::default(),
            content,
            children: Vec::new(),
        }
    }

    #[test]
    fn project_file_export_preview_commit_move_and_reopen() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("evaluation.khr");
        let clean_path = dir.path().join("clean.png");
        let exported_path = dir.path().join("white-export.png");
        let returned_path = dir.path().join("return.png");
        let preview_path = dir.path().join("preview.png");

        let (w, h) = (160, 220);
        let mut clean = RgbImage::from_fn(w, h, |x, y| {
            if (20..138).contains(&x) && (53..131).contains(&y) {
                Rgb([245; 3])
            } else if (x + y / 2) % 16 < 7 {
                Rgb([97, 147, 160])
            } else {
                Rgb([120, 169, 178])
            }
        });
        for x in 20..138 {
            clean.put_pixel(x, 53, Rgb([35; 3]));
            clean.put_pixel(x, 130, Rgb([35; 3]));
        }
        let mut original = clean.clone();
        for y in 72..114 {
            for x in 55..105 {
                original.put_pixel(x, y, Rgb([20; 3]));
            }
        }
        save_new(&clean_path, clean.clone())?;
        let mut donor = RgbImage::from_pixel(w, h, Rgb([255; 3]));
        // One translated inscription spans both edges of the source mask, while
        // the unrelated mark at the page bottom must never reach the project.
        for y in 86..98 {
            for x in 40..123 {
                donor.put_pixel(x, y, Rgb([20, 66, 155]));
            }
        }
        for y in 106..119 {
            for x in 70..96 {
                donor.put_pixel(x, y, Rgb([25; 3]));
            }
        }
        for x in 7..22 {
            donor.put_pixel(x, 185, Rgb([0; 3]));
        }
        save_new(&returned_path, donor)?;

        let bytes = encoded(original)?;
        let file = Hash::of(&bytes);
        let mut session = Session::create(&path, Meta::default())?;
        let page = Ref::try_from("$page".to_owned())?;
        let oid = Ref::try_from("$source".to_owned())?;
        let mask = part(Mask::default());
        let raster = part(Raster {
            offset: Offset { x: 0, y: 0 },
        });
        let rect = Rect {
            x: 55,
            y: 72,
            width: 50,
            height: 42,
        };
        let cleanup: Vec<u8> = (0..50 * 42).flat_map(|_| [245, 245, 245, 255]).collect();
        session.apply(Edit {
            label: "Seed source and clean-up".to_owned(),
            ops: vec![
                Op::AddFile { bytes },
                Op::AddPage {
                    id: Some(page.clone()),
                    index: 0,
                    size: None,
                    background: Some(file),
                    region: None,
                    name: Some("synthetic".into()),
                },
                Op::AddLayer {
                    id: Some(oid),
                    page,
                    parent: None,
                    index: 0,
                    layer: layer(
                        "Source".into(),
                        Content::Block(Box::new(Block {
                            role: Default::default(),
                            source: Default::default(),
                            translation: None,
                            mask,
                            cleanup: raster,
                        })),
                    ),
                },
                Op::WritePixels {
                    layer: Ref::try_from("$source.mask".to_owned())?,
                    rect,
                    pixels: vec![255; 50 * 42],
                },
                Op::WritePixels {
                    layer: Ref::try_from("$source.cleanup".to_owned())?,
                    rect,
                    pixels: cleanup,
                },
            ],
        })?;
        let id = session
            .project()
            .pages()
            .next()
            .ok_or("test page not added")?
            .id;
        let before = session.project();
        let Content::Block(block) = &before.page(id)?.layers[0].content else {
            return Err("source block not found".into());
        };
        let (mask_id, cleanup_id) = (block.mask.id, block.cleanup.id);
        let cleanup_digest = session.tiles_hash(cleanup_id)?;
        let mask_digest = session.tiles_hash(mask_id)?;
        let raw = |p: &Path| p.to_string_lossy().into_owned();
        let args = |command: &str, paths: &[&Path]| {
            [command.to_owned(), raw(&path), "1".to_owned()]
                .into_iter()
                .chain(paths.iter().map(|p| raw(p)))
                .collect::<Vec<_>>()
        };
        drop(session);
        run(&args("export", &[&exported_path]))?;
        let exported = open_picture(&exported_path)?.into_rgb8();
        assert_eq!(*exported.get_pixel(10, 10), Rgb([255; 3]));
        assert_eq!(*exported.get_pixel(57, 73), Rgb([20; 3]));
        run(&args(
            "preview",
            &[&returned_path, &clean_path, &preview_path],
        ))?;
        let composite = open_picture(&preview_path)?.into_rgba8();
        assert_ne!(*composite.get_pixel(40, 90), Rgba([245, 245, 245, 255]));
        assert_ne!(*composite.get_pixel(122, 90), Rgba([245, 245, 245, 255]));
        for (x, y, pixel) in clean.enumerate_pixels() {
            if !((40..123).contains(&x) && (86..98).contains(&y))
                && !((70..96).contains(&x) && (106..119).contains(&y))
            {
                assert_eq!(
                    composite.get_pixel(x, y).0,
                    [pixel[0], pixel[1], pixel[2], 255]
                );
            }
        }

        let mut session = Session::open(&path, Meta::default())?;
        assert_eq!(before.page(id)?, session.project().page(id)?);
        let (patches, n) = recover_page(&session, id, open_picture(&returned_path)?)?;
        assert_eq!(patches.len(), n);
        assert_eq!(patches.len(), 1);
        let edit = import_edit(&session, id, patches)?;
        let proposed = session.preview(&edit)?;
        assert_eq!(proposed.page(id)?.layers.len(), 2);
        assert_eq!(session.project().page(id)?.layers.len(), 1);
        session.apply(edit)?;
        let pasted = session.project();
        let new_layer = &pasted.page(id)?.layers[1].children[0];
        let target = new_layer.id;
        let Content::Image(placed) = &new_layer.content else {
            return Err("expected image layer".into());
        };
        assert_eq!(placed.transform.0[0][2], 40.0);
        assert_eq!(placed.transform.0[1][2], 86.0);
        assert_eq!(session.tiles_hash(cleanup_id)?, cleanup_digest);
        assert_eq!(session.tiles_hash(mask_id)?, mask_digest);

        session.apply(Edit {
            label: "Move and scale lettering".into(),
            ops: vec![Op::TransformLayer {
                layer: target.into(),
                transform: Projection::from(Transform([[1.2, 0.0, 7.0], [0.0, 1.2, -2.0]])),
            }],
        })?;
        let transformed = session.project();
        let Content::Image(moved) = &transformed.layer(target)?.content else {
            return Err("expected image layer".into());
        };
        assert_ne!(moved.transform, placed.transform);
        session.undo()?;
        assert_eq!(session.project().layer(target)?, new_layer);
        session.undo()?;
        assert_eq!(session.project().page(id)?, before.page(id)?);
        session.redo()?;
        session.redo()?;
        assert_eq!(session.project().layer(target)?, transformed.layer(target)?);
        drop(session);
        let reopened = Session::open(&path, Meta::default())?;
        assert_eq!(
            reopened.project().layer(target)?,
            transformed.layer(target)?
        );
        assert_eq!(reopened.tiles_hash(cleanup_id)?, cleanup_digest);
        assert_eq!(reopened.tiles_hash(mask_id)?, mask_digest);
        assert_eq!(
            reopened.project().page(id)?.background,
            before.page(id)?.background
        );
        if let Some(dest) = std::env::var_os("KOHARU_TEST_OUTPUT") {
            let dest = Path::new(&dest);
            std::fs::create_dir_all(dest)?;
            for file in [path, clean_path, exported_path, returned_path, preview_path] {
                std::fs::copy(&file, dest.join(file.file_name().unwrap()))?;
            }
        }
        Ok(())
    }
    // These private fixture files are supplied at runtime; none belong in Git.
    #[test]
    #[ignore = "requires the user's 0118 original, clean plate and return"]
    fn actual_0118() -> Result<()> {
        let fixture = std::path::PathBuf::from(
            std::env::var_os("KOHARU_REAL_0118").ok_or("set KOHARU_REAL_0118")?,
        );
        let original = open_picture(&fixture.join("original.jpg"))?.into_rgb8();
        let clean = open_picture(&fixture.join("clean.png"))?.into_rgb8();
        let (w, h) = original.dimensions();
        assert_eq!(clean.dimensions(), (w, h));
        let returned = open_picture(&fixture.join("returned.jpeg"))?.into_rgb8();
        let (rw, rh) = returned.dimensions();
        // Explicit manual same-aspect resize for this known pair; not an automatic registration.
        assert!((f64::from(w) / f64::from(h) - f64::from(rw) / f64::from(rh)).abs() < 0.002);
        let resized =
            image::imageops::resize(&returned, w, h, image::imageops::FilterType::Lanczos3);
        let aligned = fixture.join("aligned.png");
        let path = fixture.join("0118-test.khr");
        let exported = fixture.join("0118-white-export.png");
        let preview = fixture.join("0118-result.png");
        save_new(&aligned, resized)?;
        let original_png = encoded(original.clone())?;
        let clean_png = encoded(clean.clone())?;
        let file = Hash::of(&original_png);
        let base = Hash::of(&clean_png);
        let pi = Ref::try_from("$page".to_owned())?;
        let mut ops = vec![
            Op::AddFile {
                bytes: original_png,
            },
            Op::AddFile { bytes: clean_png },
            Op::AddPage {
                id: Some(pi.clone()),
                index: 0,
                size: None,
                background: Some(file),
                region: None,
                name: Some("i-0118".to_owned()),
            },
            Op::AddLayer {
                id: None,
                page: pi.clone(),
                parent: None,
                index: 0,
                layer: layer(
                    "User clean plate".into(),
                    Content::Image(Image {
                        file: base,
                        transform: Transform::default(),
                    }),
                ),
            },
        ];
        // Hand-selected donor scopes for the six visible translations. The
        // fixture's wider original sampling rectangles above the first three
        // masks recover their original strokes for the white export.
        let donors = [
            (810, 102, 1242, 277),
            (601, 291, 735, 593),
            (1093, 877, 1175, 1007),
            (757, 1067, 856, 1253),
            (615, 1386, 731, 1542),
            (1103, 1385, 1215, 1514),
        ];
        for (index, (l, t, r, b)) in donors.into_iter().enumerate() {
            let (x, y) = (l * w / rw, t * h / rh);
            let (right, bottom) = (r * w / rw, b * h / rh);
            let rect = Rect {
                x: x as i32,
                y: y as i32,
                width: right - x,
                height: bottom - y,
            };
            let mut pixels = Vec::new();
            for yy in y..bottom {
                for xx in x..right {
                    // Ground truth from the supplied before/after at reviewed
                    // areas, not an assertion that Koharu ran text detection.
                    let a = original.get_pixel(xx, yy).0;
                    let b = clean.get_pixel(xx, yy).0;
                    pixels.push(if a.into_iter().zip(b).any(|(a, b)| a.abs_diff(b) > 30) {
                        255
                    } else {
                        0
                    });
                }
            }
            // Anchor opposite corners to retain the explicitly reviewed donor
            // scope, including disconnected letters; neutralized in the proof
            // accounting as these are merely test marks.
            pixels[0] = 255;
            *pixels.last_mut().unwrap() = 255;
            let label = format!("$seed{index}");
            ops.push(Op::AddLayer {
                id: Some(Ref::try_from(label.clone())?),
                page: pi.clone(),
                parent: None,
                index: index + 1,
                layer: layer(
                    format!("Reviewed area {}", index + 1),
                    Content::Block(Box::new(Block {
                        role: Default::default(),
                        source: Default::default(),
                        translation: None,
                        mask: part(Mask::default()),
                        cleanup: part(Raster::default()),
                    })),
                ),
            });
            ops.push(Op::WritePixels {
                layer: Ref::try_from(format!("{label}.mask"))?,
                rect,
                pixels,
            });
        }
        let mut session = Session::create(&path, Meta::default())?;
        session.apply(Edit {
            label: "Create one-page test copy".into(),
            ops,
        })?;
        let id = session.project().pages().next().ok_or("no test page")?.id;
        let before = session.project();
        let (patches, n) = recover_page(&session, id, open_picture(&aligned)?)?;
        let counts: Vec<_> = patches
            .iter()
            .map(|p| {
                (
                    p.seed + 1,
                    p.rgba.iter().filter(|p| p[3] > 0).count(),
                    p.bounds,
                )
            })
            .collect();
        eprintln!("0118: 6 expected lettering groups; recovered {counts:?}");
        assert_eq!(patches.len(), n);
        assert_eq!(patches.len(), 6);
        drop(session);
        let raw = |p: &Path| p.to_string_lossy().into_owned();
        run(&["export".into(), raw(&path), "1".into(), raw(&exported)])?;
        run(&[
            "preview".into(),
            raw(&path),
            "1".into(),
            raw(&aligned),
            raw(&fixture.join("clean.png")),
            raw(&preview),
        ])?;
        run(&[
            "apply".into(),
            raw(&path),
            "1".into(),
            raw(&aligned),
            "--confirmed-copy".into(),
        ])?;
        let reopened = Session::open(&path, Meta::default())?;
        let now = reopened.project();
        assert_eq!(now.page(id)?.background, before.page(id)?.background);
        assert_eq!(
            &now.page(id)?.layers[..7],
            before.page(id)?.layers.as_slice()
        );
        assert_eq!(now.page(id)?.layers[7].children.len(), 6);
        assert_eq!(Hash::of(&reopened.file(&base)?), base);
        Ok(())
    }
    #[test]
    #[ignore = "requires the user's 0117 original and Gemini return"]
    fn actual_0117_upper_and_mismatched_return() -> Result<()> {
        let dir = std::path::PathBuf::from(
            std::env::var_os("KOHARU_REAL_0117").ok_or("set KOHARU_REAL_0117")?,
        );
        let original = open_picture(&dir.join("original.jpg"))?;
        let (w, h) = (original.width(), original.height());
        let translated = open_picture(&dir.join("returned.jpeg"))?.into_rgb8();
        let (rw, rh) = translated.dimensions();
        assert!((w as f64 / h as f64 - rw as f64 / rh as f64).abs() < 0.002);
        let resize =
            |p: &RgbImage| image::imageops::resize(p, w, h, image::imageops::FilterType::Lanczos3);
        let returned = resize(&translated);
        let p = dir.join("0117-upper-evaluation.khr");
        let bytes = encoded(original)?;
        let file = Hash::of(&bytes);
        let mut session = Session::create(&p, Meta::default())?;
        let pi = Ref::try_from("$page".to_owned())?;
        session.apply(Edit {
            label: "Open the original 0117 scan".into(),
            ops: vec![
                Op::AddFile { bytes },
                Op::AddPage {
                    id: Some(pi),
                    index: 0,
                    size: None,
                    background: Some(file),
                    region: None,
                    name: Some("i-0117".into()),
                },
            ],
        })?;
        let id = session
            .project()
            .pages()
            .next()
            .ok_or("missing test page")?
            .id;
        // Deliberately inset title seed on the vertical axis: a rectangle
        // clipped at these edges would cut through the round numeral and strokes.
        // Use text interiors, not Gemini's redrawn rectangular frames.
        let boxes = [
            (907, 126, 1262, 164),
            (778, 386, 902, 607),
            (514, 471, 693, 695),
            (193, 607, 337, 834),
            (202, 998, 288, 1179),
            (760, 893, 954, 1162),
            (950, 470, 1108, 553),
            (1232, 446, 1386, 536),
            (1251, 834, 1400, 921),
            (423, 429, 497, 541),
            (398, 579, 503, 718),
            (510, 742, 575, 900),
        ];
        let seeds = boxes.map(|(l, t, r, b)| {
            let (x, y) = (l * w / rw, t * h / rh);
            Area {
                x,
                y,
                width: r * w / rw - x,
                height: b * h / rh - y,
            }
        });
        let points: Vec<_> = returned.pixels().map(|p| p.0).collect();
        let patches = recover(w, h, &points, &seeds).map_err(|e| format!("{e:?}"))?;
        assert_eq!(patches.len(), 12);
        let title = patches
            .iter()
            .find(|p| p.seed == 0)
            .ok_or("title was not recovered")?;
        assert!(title.bounds.y < seeds[0].y);
        assert!(title.bounds.y + title.bounds.height > seeds[0].y + seeds[0].height);
        let title_ink = title.rgba.iter().filter(|p| p[3] > 0).count();
        assert!(title_ink > 3500);
        let mut proof = RgbaImage::new(w, h);
        let mut blues = 0usize;
        for patch in &patches {
            let b = patch.bounds;
            if (6..=8).contains(&patch.seed) {
                assert!(
                    patch
                        .rgba
                        .iter()
                        .any(|p| p[3] > 125 && p[2] > p[0].saturating_add(35))
                );
                blues += 1;
            }
            let layer = RgbaImage::from_raw(
                b.width,
                b.height,
                patch.rgba.iter().flatten().copied().collect(),
            )
            .ok_or("bad proof pixels")?;
            image::imageops::overlay(&mut proof, &layer, b.x as i64, b.y as i64);
        }
        assert_eq!(blues, 3);
        assert!(proof.get_pixel(1280, 2000).0[3] == 0);
        save_new(&dir.join("0117-upper-lettering.png"), proof)?;
        let edit = import_edit(&session, id, patches)?;
        session.apply(edit)?;
        let before_wrong = session.project();
        assert_eq!(before_wrong.page(id)?.layers[0].children.len(), 12);
        eprintln!(
            "0117 upper: 12/12 groups, {title_ink} title ink pixels, 3 blue effects; no printed folio imported"
        );
        if let Some(wrong) = std::env::var_os("KOHARU_WRONG_0118") {
            let wrong = resize(&open_picture(Path::new(&wrong))?.into_rgb8());
            let p: Vec<_> = wrong.pixels().map(|p| p.0).collect();
            let wrong_patches = recover(w, h, &p, &seeds).unwrap_or_default();
            let selected = wrong_patches.len();
            assert_eq!(missed_regions(&wrong_patches, 12).len(), 12 - selected);
            print_coverage(&wrong_patches, 12);
            eprintln!(
                "Negative control: 0118 wrong return passes dimensions and matches {selected}/12 seed scopes; deliberately not committed"
            );
            assert!(selected < 12);
            assert_eq!(session.project(), before_wrong);
        }
        drop(session);
        let session = Session::open(&p, Meta::default())?;
        assert_eq!(session.project().page(id)?.layers[0].children.len(), 12);
        assert_eq!(Hash::of(&session.file(&file)?), file);
        Ok(())
    }
}
