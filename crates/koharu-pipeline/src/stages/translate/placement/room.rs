use std::collections::HashMap;

use koharu_ml::koharu_layout_highres::{Split, split, straddles};
use koharu_scene::{Content, Layer, LayerId, Page, Project, Role};
use kurbo::{BezPath, Rect, Shape as _};
use rayon::prelude::*;

use super::simplify::simplified;
use crate::{Error, Result};

pub(super) struct Placement<'p> {
    pub(super) page: &'p Page,
    pub(super) holder: Option<&'p Layer>,
    /// The balloon and its room. Free text has no balloon, and a sound
    /// effect in a balloon keeps its source frame.
    pub(super) room: Option<(LayerId, Option<BezPath>)>,
}

/// Each balloon's flood by its id, kept from one placement pass for the next,
/// which cuts its rooms reaching further.
pub(super) type Floods = HashMap<LayerId, Split>;

struct Requests<'a> {
    targets: Vec<(usize, LayerId)>,
    outline: &'a str,
    children: &'a [Layer],
}

/// The resolved page, holder, and room for each request in input order.
/// Balloons partition in parallel at this pass's expansion distance, each
/// from its flood in `floods` when an earlier pass left one, else flooded
/// and kept there. An absent request keeps its old placement. Each block ID
/// occurs at most once per pass so its room can be moved out of the partition.
pub(super) fn for_blocks<'p>(
    project: &'p Project,
    page: &'p Page,
    blocks: impl IntoIterator<Item = Option<(LayerId, Role)>>,
    past: f64,
    floods: &mut Floods,
) -> Result<Vec<Placement<'p>>> {
    let mut requests = HashMap::<LayerId, Requests<'_>>::new();
    let mut result = Vec::new();
    for block in blocks {
        let index = result.len();
        let Some((id, role)) = block else {
            result.push(Placement {
                page,
                holder: None,
                room: None,
            });
            continue;
        };
        let (block_page, holder) = project.parent(id)?;
        result.push(Placement {
            page: block_page,
            holder,
            room: None,
        });
        let Some(Layer {
            id: holder,
            content: Content::Balloon(balloon),
            children,
            ..
        }) = holder
        else {
            continue;
        };
        match role {
            Role::Sfx => result[index].room = Some((*holder, None)),
            Role::Text => requests
                .entry(*holder)
                .or_insert_with(|| Requests {
                    outline: balloon.outline.as_str(),
                    children,
                    targets: Vec::new(),
                })
                .targets
                .push((index, id)),
        }
    }
    if requests.is_empty() {
        return Ok(result);
    }

    let mut page_boxes = Vec::new();
    collect_texts(&page.layers, true, &mut page_boxes);
    let kept = &*floods;
    let partitions = requests
        .into_par_iter()
        .map(|(holder, request)| {
            let mut flooded = None;
            let placed = partition(request, &page_boxes, past, |outline, groups, past| {
                if let Some(flood) = kept
                    .get(&holder)
                    .filter(|flood| flood.is_of(outline, groups))
                {
                    return flood.rooms(past);
                }
                flooded.insert(split(outline, groups)).rooms(past)
            })?;
            Ok((holder, placed, flooded))
        })
        .collect::<Result<Vec<_>>>()?;
    for (holder, placed, flooded) in partitions {
        if let Some(split) = flooded {
            floods.insert(holder, split);
        }
        for (index, outline) in placed {
            result[index].room = Some((holder, Some(outline)));
        }
    }
    Ok(result)
}

/// Split the balloon among its own source boxes and the neighbouring boxes
/// that reach into its bounds, since their clean-up can cover its lettering.
/// A text straddling a shared balloon uses its source frame as free text,
/// while its box still seeds the partition. Accepted rooms reach `past`
/// beyond their shared dividing lines and their outlines are simplified.
fn partition(
    request: Requests<'_>,
    page_boxes: &[(LayerId, Rect)],
    past: f64,
    split: impl FnOnce(&BezPath, &[Vec<Rect>], f64) -> Vec<BezPath>,
) -> Result<Vec<(usize, BezPath)>> {
    let outline = BezPath::from_svg(request.outline)
        .map_err(|_| Error::invalid("a balloon's outline isn't a path"))?;
    let mut own = Vec::new();
    collect_texts(request.children, false, &mut own);
    let bounds = outline.bounding_box();
    let groups: Vec<_> = own
        .iter()
        .chain(page_boxes.iter().filter(|(id, rect)| {
            own.iter().all(|(child, _)| child != id) && rect.intersect(bounds).area() > 0.0
        }))
        .map(|(_, rect)| vec![*rect])
        .collect();
    let mut eligible = Vec::new();
    for (index, id) in request.targets {
        if let Some(at) = own.iter().position(|(child, _)| *child == id)
            && (groups.len() <= 1 || !straddles(&outline, &groups[at]))
        {
            eligible.push((index, at));
        }
    }
    if eligible.is_empty() {
        return Ok(Vec::new());
    }

    let mut partition: Vec<_> = split(&outline, &groups, past)
        .into_iter()
        .map(Some)
        .collect();
    Ok(eligible
        .into_iter()
        .filter_map(|(index, at)| {
            let path = partition.get_mut(at)?.take()?;
            Some((index, simplified(path)))
        })
        .collect())
}

/// The text blocks among `layers`, and among their children when `deep`,
/// with where their sources lie.
fn collect_texts(layers: &[Layer], deep: bool, found: &mut Vec<(LayerId, Rect)>) {
    for layer in layers {
        if let Content::Block(text) = &layer.content
            && text.role == Role::Text
            && let Some(rect) = text.source.bounds()
        {
            found.push((layer.id, rect));
        }
        if deep {
            collect_texts(&layer.children, deep, found);
        }
    }
}

#[cfg(test)]
mod tests;
