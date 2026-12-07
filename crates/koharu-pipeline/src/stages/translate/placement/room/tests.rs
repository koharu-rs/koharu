use std::cell::Cell;

use anyhow::{Context as _, Result as AnyResult};
use koharu_ml::koharu_layout_highres::rooms;
use koharu_scene::{Edit, Session};
use kurbo::{Affine, PathEl, Point, Vec2};
use serde_json::{Value, json};

use super::*;

fn path_bits(path: &BezPath) -> Vec<u64> {
    let point = |p: Point| [p.x.to_bits(), p.y.to_bits()];
    let mut result = Vec::new();
    for &el in path.elements() {
        match el {
            PathEl::MoveTo(p) => {
                result.push(0);
                result.extend(point(p));
            }
            PathEl::LineTo(p) => {
                result.push(1);
                result.extend(point(p));
            }
            PathEl::QuadTo(a, b) => {
                result.push(2);
                result.extend(point(a));
                result.extend(point(b));
            }
            PathEl::CurveTo(a, b, c) => {
                result.push(3);
                result.extend(point(a));
                result.extend(point(b));
                result.extend(point(c));
            }
            PathEl::ClosePath => result.push(4),
        }
    }
    result
}

#[derive(Clone, Copy)]
enum Form {
    Regular,
    Irregular,
    Conjoined,
}

impl Form {
    fn outline(self) -> AnyResult<BezPath> {
        Ok(match self {
            Self::Regular => {
                BezPath::from_svg("M105 30 C220 30 220 170 105 170 C-10 170 -10 30 105 30 Z")?
            }
            Self::Irregular => BezPath::from_svg(
                "M20 70 L55 49 L75 24 L116 35 L153 20 L168 53 L198 70 L177 99 L195 129 L161 137 L168 169 L125 155 L117 183 L87 157 L55 167 L52 139 L15 121 L33 95 Z",
            )?,
            Self::Conjoined => {
                // Radial union of circles, following the upstream waist fixture.
                let origin = Point::new(105., 100.);
                let mut path = BezPath::new();
                for index in 0..128 {
                    let angle = f64::from(index) * std::f64::consts::TAU / 128.;
                    let dir = Vec2::new(angle.cos(), angle.sin());
                    let radius = [-50., 50.]
                        .into_iter()
                        .map(|x| {
                            let b = dir.x * x;
                            b + (b * b + 60_f64.powi(2) - x * x).sqrt()
                        })
                        .fold(0., f64::max);
                    let p = origin + dir * radius;
                    if index == 0 {
                        path.move_to(p);
                    } else {
                        path.line_to(p);
                    }
                }
                path.close_path();
                path
            }
        })
    }
}

#[derive(Clone, Copy)]
struct Spec {
    form: Form,
    blocks: usize,
    scale: f64,
    overlap: bool,
    straddlers: usize,
    neighbour: bool,
}

const fn spec(form: Form, blocks: usize, scale: f64) -> Spec {
    Spec {
        form,
        blocks,
        scale,
        overlap: false,
        straddlers: 0,
        neighbour: false,
    }
}

fn block(rect: Rect, role: &str) -> Value {
    json!({"kind":"block","role":role,"source":{"frame":{"box":{"bounds":{
        "x":rect.x0,"y":rect.y0,"width":rect.width(),"height":rect.height()
    }}}}})
}

fn page(specs: &[Spec], resolution: (u32, u32)) -> AnyResult<Project> {
    let tmp = tempfile::tempdir()?;
    let mut session = Session::create(tmp.path().join("rooms.khr"), Default::default())?;
    let mut ops = vec![json!({"op":"add_page","id":"$p","index":0,
        "size":{"width":resolution.0,"height":resolution.1}})];
    let mut on_page = 0;
    for (index, s) in specs.iter().enumerate() {
        let affine =
            Affine::translate((32.25 + 710. * index as f64, 34.75)) * Affine::scale(s.scale);
        let outline = affine * s.form.outline()?;
        let label = format!("$b{index}");
        ops.push(
            json!({"op":"add_layer","id":label,"page":"$p","index":on_page,
            "layer":{"kind":"balloon","outline":outline.to_svg()}}),
        );
        on_page += 1;
        let mut sibling = 0;
        for i in 0..s.blocks {
            let (x, y) = [
                (50., 100.),
                (150., 100.),
                (83., 76.),
                (125., 125.),
                (83., 122.),
            ][i];
            let rect = if i < s.straddlers {
                Rect::new(-30., 80. + i as f64 * 8., 14., 110. + i as f64 * 8.)
            } else if s.overlap && i == s.straddlers {
                Rect::new(38., 62., 166., 130.)
            } else {
                Rect::from_center_size((x, y), (25., 22.))
            };
            ops.push(
                json!({"op":"add_layer","page":"$p","parent":label,"index":sibling,
                "layer":block(affine.transform_rect_bbox(rect),"text")}),
            );
            sibling += 1;
        }
        // Sound effects are neither requested nor included in the partition.
        ops.push(
            json!({"op":"add_layer","page":"$p","parent":label,"index":sibling,
            "layer":block(affine.transform_rect_bbox(Rect::new(70.,90.,110.,115.)),"sfx")}),
        );
        if s.neighbour {
            ops.push(
                json!({"op":"add_layer","id":format!("$g{index}"),"page":"$p","index":on_page,
                "layer":{"kind":"group"}}),
            );
            on_page += 1;
            ops.push(
                json!({"op":"add_layer","page":"$p","parent":format!("$g{index}"),"index":0,
                "layer":block(affine.transform_rect_bbox(Rect::new(130.,116.,207.,145.)),"text")}),
            );
        }
    }
    session.apply(Edit {
        label: "Partition fixture".into(),
        ops: ops
            .into_iter()
            .map(serde_json::from_value)
            .collect::<Result<_, _>>()?,
    })?;
    Ok(session.project())
}

// The previous per-block path, kept here as the geometry oracle.
fn repeated(
    outline: &str,
    children: &[Layer],
    layers: &[Layer],
    block: LayerId,
    past: f64,
) -> AnyResult<Option<BezPath>> {
    let outline = BezPath::from_svg(outline)?;
    let mut texts = Vec::new();
    collect_texts(children, false, &mut texts);
    let at = texts.iter().position(|(id, _)| *id == block);
    let own = texts.len();
    let reach = outline.bounding_box();
    collect_texts(layers, true, &mut texts);
    let groups: Vec<_> = texts
        .iter()
        .enumerate()
        .filter(|(index, (id, rect))| {
            *index < own
                || (!texts[..own].iter().any(|(mine, _)| mine == id)
                    && rect.intersect(reach).area() > 0.0)
        })
        .map(|(_, (_, rect))| vec![*rect])
        .collect();
    let Some(at) = at else { return Ok(None) };
    if groups.len() > 1 && straddles(&outline, &groups[at]) {
        return Ok(None);
    }
    Ok(rooms(&outline, &groups, past)
        .into_iter()
        .nth(at)
        .map(simplified))
}

#[test]
fn shared_partitions_match_the_per_block_rooms() -> AnyResult<()> {
    use Form::*;
    let mut matrix = Vec::new();
    for (form, shape) in [
        (Regular, "regular"),
        (Irregular, "irregular"),
        (Conjoined, "conjoined"),
    ] {
        for blocks in [1, 2, 3, 5] {
            for (scale, resolution) in
                [(0.37, (400, 600)), (1., (1100, 1600)), (2.35, (2600, 3800))]
            {
                matrix.push((
                    format!("{shape}-{blocks}-{scale}"),
                    spec(form, blocks, scale),
                    resolution,
                ));
            }
        }
    }
    matrix.extend([
        (
            "overlap".into(),
            Spec {
                overlap: true,
                ..spec(Irregular, 5, 1.)
            },
            (1100, 1600),
        ),
        (
            "straddler and neighbour".into(),
            Spec {
                straddlers: 1,
                neighbour: true,
                ..spec(Conjoined, 5, 1.)
            },
            (1100, 1600),
        ),
        (
            "all straddle".into(),
            Spec {
                straddlers: 2,
                ..spec(Regular, 2, 1.)
            },
            (1100, 1600),
        ),
        (
            "lone straddler".into(),
            Spec {
                straddlers: 1,
                ..spec(Regular, 1, 1.)
            },
            (1100, 1600),
        ),
        (
            "one with neighbour".into(),
            Spec {
                neighbour: true,
                ..spec(Regular, 1, 1.)
            },
            (1100, 1600),
        ),
    ]);
    for (name, spec, resolution) in matrix {
        let project = page(&[spec], resolution)?;
        let on = project.pages().next().context("a page")?;
        let holder = &on.layers[0];
        let Content::Balloon(ref balloon) = holder.content else {
            anyhow::bail!("expected a balloon");
        };
        let outline = balloon.outline.as_str();
        let children = &holder.children;
        // Reverse the requests so they differ from the source-group ordering.
        let requests: Vec<_> = children
            .iter()
            .rev()
            .map(|layer| match &layer.content {
                Content::Block(block) => Some((layer.id, block.role)),
                _ => None,
            })
            .collect();

        let mut second_pass = requests.clone();
        let mut floods = Floods::default();
        let mut page_boxes = Vec::new();
        collect_texts(&on.layers, true, &mut page_boxes);
        for (past, targets) in [
            (0., requests.as_slice()),
            (12.5 * spec.scale, requests.as_slice()),
        ] {
            let placed = for_blocks(&project, on, targets.iter().copied(), past, &mut floods)?;
            let mut expected = Vec::new();
            for (index, (&target, got)) in targets.iter().zip(&placed).enumerate() {
                let (id, role) = target.context("missing request")?;
                assert!(std::ptr::eq(got.page, on));
                assert!(
                    got.holder
                        .is_some_and(|parent| std::ptr::eq(parent, holder))
                );
                let got = &got.room;
                if role == Role::Sfx {
                    assert!(matches!(got, Some((parent, None)) if *parent == holder.id));
                    continue;
                }
                let old = repeated(outline, children, &on.layers, id, past)?;
                if let Some(path) = old {
                    expected.push((index, path_bits(&path)));
                    assert_eq!(
                        got.as_ref()
                            .map(|(parent, path)| (*parent, path.as_ref().map(path_bits))),
                        Some((holder.id, Some(path_bits(&path)))),
                        "{name}, {past}, block {index}"
                    );
                } else {
                    assert!(got.is_none(), "{name}, {past}, block {index}");
                    if past == 0. {
                        second_pass[index] = None;
                    }
                }
            }

            let calls = Cell::new(0);
            let request = Requests {
                outline,
                children,
                targets: targets
                    .iter()
                    .enumerate()
                    .filter_map(|(i, target)| {
                        target
                            .filter(|(_, role)| *role == Role::Text)
                            .map(|(id, _)| (i, id))
                    })
                    .collect(),
            };
            let counted = partition(request, &page_boxes, past, |outline, groups, past| {
                calls.set(calls.get() + 1);
                if spec.neighbour {
                    assert_eq!(groups.len(), spec.blocks + 1, "{name}");
                }
                rooms(outline, groups, past)
            })?;
            assert_eq!(
                calls.get(),
                usize::from(!expected.is_empty()),
                "{name}, {past}"
            );
            assert_eq!(
                counted
                    .iter()
                    .map(|(index, path)| (*index, path_bits(path)))
                    .collect::<Vec<_>>(),
                expected,
                "{name}, {past}"
            );

            if past == 0. && spec.straddlers > 0 {
                let rejected = second_pass.iter().filter(|target| target.is_none()).count();
                assert_eq!(
                    rejected,
                    if spec.blocks == 1 { 0 } else { spec.straddlers },
                    "{name}"
                );
            }
            if past > 0. {
                let second =
                    for_blocks(&project, on, second_pass.iter().copied(), past, &mut floods)?;
                for ((target, first), second) in second_pass.iter().zip(placed).zip(second) {
                    let bits = |placement: &Placement<'_>| {
                        placement
                            .room
                            .as_ref()
                            .map(|(holder, path)| (*holder, path.as_ref().map(path_bits)))
                    };
                    assert_eq!(
                        bits(&second),
                        target.is_some().then(|| bits(&first)).flatten(),
                        "{name}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn shared_rooms_follow_interleaved_requests_across_balloons() -> AnyResult<()> {
    use Form::*;
    let project = page(
        &[
            spec(Regular, 2, 0.6),
            Spec {
                straddlers: 1,
                neighbour: true,
                ..spec(Irregular, 3, 0.8)
            },
            spec(Conjoined, 5, 0.5),
        ],
        (2400, 1000),
    )?;
    let on = project.pages().next().context("a page")?;
    let requests: Vec<_> = (0..5)
        .flat_map(|index| {
            on.layers.iter().rev().filter_map(move |holder| {
                let Content::Balloon(ref balloon) = holder.content else {
                    return None;
                };
                let child = holder.children.get(index)?;
                let Content::Block(block) = &child.content else {
                    return None;
                };
                Some((holder, balloon, child.id, block.role))
            })
        })
        .collect();
    let pool = rayon::ThreadPoolBuilder::new().num_threads(4).build()?;
    let actual = pool.install(|| {
        for_blocks(
            &project,
            on,
            requests.iter().map(|(_, _, id, role)| Some((*id, *role))),
            7.5,
            &mut Floods::default(),
        )
    })?;
    for ((holder, balloon, id, role), got) in requests.into_iter().zip(actual) {
        let expected = match role {
            Role::Sfx => Some((holder.id, None)),
            Role::Text => repeated(
                balloon.outline.as_str(),
                &holder.children,
                &on.layers,
                id,
                7.5,
            )?
            .map(|path| (holder.id, Some(path_bits(&path)))),
        };
        assert_eq!(
            got.room
                .map(|(parent, path)| (parent, path.as_ref().map(path_bits))),
            expected
        );
    }
    Ok(())
}
