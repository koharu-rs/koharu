//! Hayai Inpaint Nano: fast CPU/ONNX 512x512 manga inpainter.
//!
//! Checkpoint:
//! https://huggingface.co/JustANormalTinkerer/hayai-inpaint-nano/tree/85164ed9a23febf7d17ac8a303b89acf78262764
//! Upstream pipeline reference:
//! Greedy 512x512 ROI clustering (>= 72px surrounding context) with
//! raised-cosine feathered multi-tile fallback (overlap = 144px) for large regions.

mod model;

use std::f32::consts::PI;

use anyhow::{Context, Result};
use image::{GrayImage, Luma, Rgb, RgbImage};
use imageproc::region_labelling::{Connectivity, connected_components};
use koharu_runtime::Repository;

use self::model::{Model, TILE_SIZE};
use crate::image::symmetric_index;

const REPOSITORY: Repository = Repository::model(
    "JustANormalTinkerer/hayai-inpaint-nano",
    "85164ed9a23febf7d17ac8a303b89acf78262764",
);
const MODEL_FILE: &str = "hayai_inpaint_nano_512.onnx";

const CONTEXT_PAD: u32 = 72;
const TILE_OVERLAP: u32 = 144;

#[derive(Debug)]
pub struct HayaiInpaintNano {
    model: Model,
}

impl HayaiInpaintNano {
    pub async fn load() -> Result<Self> {
        let [weights] = REPOSITORY
            .resolve([MODEL_FILE])
            .await
            .context("failed to resolve Hayai Inpaint Nano weights")?;
        Self::from_path(&weights)
    }

    pub fn from_path(path: &std::path::Path) -> Result<Self> {
        let model = Model::load(path)?;
        Ok(Self { model })
    }

    pub fn inference(&self, image: &RgbImage, mask: &GrayImage) -> Result<RgbImage> {
        let (w, h) = image.dimensions();
        if (w, h) != mask.dimensions() {
            anyhow::bail!(
                "image dimensions ({w}x{h}) do not match mask dimensions ({}x{})",
                mask.width(),
                mask.height()
            );
        }
        if !mask.pixels().any(|p| p.0[0] > 0) {
            return Ok(image.clone());
        }

        let tile = TILE_SIZE as u32;
        let ww = w.max(tile);
        let wh = h.max(tile);

        let mut work_img = RgbImage::new(ww, wh);
        for y in 0..wh {
            let sy = symmetric_index(y, h);
            for x in 0..ww {
                let sx = symmetric_index(x, w);
                work_img.put_pixel(x, y, *image.get_pixel(sx, sy));
            }
        }

        let mut work_hole = vec![0_u8; (ww * wh) as usize];
        for y in 0..h {
            for x in 0..w {
                if mask.get_pixel(x, y).0[0] > 0 {
                    work_hole[(y * ww + x) as usize] = 1;
                }
            }
        }

        let clusters = cluster_mask_for_fixed_tiles(&work_hole, ww, wh, tile, CONTEXT_PAD);
        for [cx1, cy1, cx2, cy2] in clusters {
            if cx2 - cx1 <= tile && cy2 - cy1 <= tile {
                let tx = ((cx1 + cx2) as i32 - tile as i32)
                    .div_euclid(2)
                    .clamp(0, (ww - tile) as i32) as u32;
                let ty = ((cy1 + cy2) as i32 - tile as i32)
                    .div_euclid(2)
                    .clamp(0, (wh - tile) as i32) as u32;

                if !any_hole_in_rect(&work_hole, ww, tx, ty, tile, tile) {
                    continue;
                }

                let pred = self.run_tile(&work_img, &work_hole, ww, tx, ty)?;

                let sx1 = if tx == 0 { 0 } else { CONTEXT_PAD };
                let sy1 = if ty == 0 { 0 } else { CONTEXT_PAD };
                let sx2 = if tx + tile >= ww {
                    tile
                } else {
                    tile - CONTEXT_PAD
                };
                let sy2 = if ty + tile >= wh {
                    tile
                } else {
                    tile - CONTEXT_PAD
                };

                for ly in 0..tile {
                    let wy = ty + ly;
                    let in_cluster_y = wy >= cy1 && wy < cy2;
                    let in_safe_y = ly >= sy1 && ly < sy2;
                    for lx in 0..tile {
                        let wx = tx + lx;
                        let in_commit = (in_cluster_y && wx >= cx1 && wx < cx2)
                            || (in_safe_y && lx >= sx1 && lx < sx2);
                        let hole_idx = (wy * ww + wx) as usize;
                        if in_commit && work_hole[hole_idx] > 0 {
                            let p_idx = ((ly * tile + lx) * 3) as usize;
                            let rgb = [
                                pred[p_idx].round().clamp(0.0, 255.0) as u8,
                                pred[p_idx + 1].round().clamp(0.0, 255.0) as u8,
                                pred[p_idx + 2].round().clamp(0.0, 255.0) as u8,
                            ];
                            work_img.put_pixel(wx, wy, Rgb(rgb));
                            work_hole[hole_idx] = 0;
                        }
                    }
                }
            } else {
                let xs = tile_coords(
                    cx1.saturating_sub(CONTEXT_PAD),
                    (cx2 + CONTEXT_PAD).min(ww),
                    tile,
                    ww,
                    TILE_OVERLAP,
                );
                let ys = tile_coords(
                    cy1.saturating_sub(CONTEXT_PAD),
                    (cy2 + CONTEXT_PAD).min(wh),
                    tile,
                    wh,
                    TILE_OVERLAP,
                );
                let mut scheduled = Vec::new();
                for &ty in &ys {
                    for &tx in &xs {
                        if any_hole_in_rect(&work_hole, ww, tx, ty, tile, tile) {
                            scheduled.push((tx, ty));
                        }
                    }
                }
                if scheduled.is_empty() {
                    continue;
                }

                let ux1 = scheduled.iter().map(|&(tx, _)| tx).min().unwrap_or(0);
                let uy1 = scheduled.iter().map(|&(_, ty)| ty).min().unwrap_or(0);
                let ux2 = scheduled
                    .iter()
                    .map(|&(tx, _)| tx + tile)
                    .max()
                    .unwrap_or(tile);
                let uy2 = scheduled
                    .iter()
                    .map(|&(_, ty)| ty + tile)
                    .max()
                    .unwrap_or(tile);
                let uw = (ux2 - ux1) as usize;
                let uh = (uy2 - uy1) as usize;

                let mut accum = vec![0.0_f32; uw * uh * 3];
                let mut weight = vec![0.0_f32; uw * uh];
                let ov_y = if ys.len() > 1 {
                    TILE_OVERLAP as usize
                } else {
                    0
                };
                let ov_x = if xs.len() > 1 {
                    TILE_OVERLAP as usize
                } else {
                    0
                };
                let first_x = xs[0];
                let last_x = *xs.last().unwrap_or(&0);
                let first_y = ys[0];
                let last_y = *ys.last().unwrap_or(&0);

                for (tx, ty) in scheduled {
                    let pred = self.run_tile(&work_img, &work_hole, ww, tx, ty)?;
                    let (wy_weights, wx_weights) = feather_1d(
                        TILE_SIZE,
                        ov_y,
                        ov_x,
                        ty > first_y,
                        ty < last_y,
                        tx > first_x,
                        tx < last_x,
                    );
                    let lx0 = (tx - ux1) as usize;
                    let ly0 = (ty - uy1) as usize;
                    for dy in 0..TILE_SIZE {
                        let wy_w = wy_weights[dy];
                        for dx in 0..TILE_SIZE {
                            let w = wy_w * wx_weights[dx];
                            let u_idx = (ly0 + dy) * uw + (lx0 + dx);
                            let p_idx = (dy * TILE_SIZE + dx) * 3;
                            accum[u_idx * 3] += pred[p_idx] * w;
                            accum[u_idx * 3 + 1] += pred[p_idx + 1] * w;
                            accum[u_idx * 3 + 2] += pred[p_idx + 2] * w;
                            weight[u_idx] += w;
                        }
                    }
                }

                let uw_u32 = uw as u32;
                let uh_u32 = uh as u32;
                let sx1 = if ux1 == 0 { 0 } else { CONTEXT_PAD };
                let sy1 = if uy1 == 0 { 0 } else { CONTEXT_PAD };
                let sx2 = if ux2 >= ww {
                    uw_u32
                } else {
                    uw_u32 - CONTEXT_PAD
                };
                let sy2 = if uy2 >= wh {
                    uh_u32
                } else {
                    uh_u32 - CONTEXT_PAD
                };

                for dy in 0..uh_u32 {
                    let wy = uy1 + dy;
                    let in_cluster_y = wy >= cy1 && wy < cy2;
                    let in_safe_y = dy >= sy1 && dy < sy2;
                    for dx in 0..uw_u32 {
                        let wx = ux1 + dx;
                        let in_commit = (in_cluster_y && wx >= cx1 && wx < cx2)
                            || (in_safe_y && dx >= sx1 && dx < sx2);
                        let hole_idx = (wy * ww + wx) as usize;
                        let u_idx = (dy * uw_u32 + dx) as usize;
                        let wt = weight[u_idx];
                        if in_commit && work_hole[hole_idx] > 0 && wt > 1e-6 {
                            let inv = 1.0 / wt;
                            let rgb = [
                                (accum[u_idx * 3] * inv).round().clamp(0.0, 255.0) as u8,
                                (accum[u_idx * 3 + 1] * inv).round().clamp(0.0, 255.0) as u8,
                                (accum[u_idx * 3 + 2] * inv).round().clamp(0.0, 255.0) as u8,
                            ];
                            work_img.put_pixel(wx, wy, Rgb(rgb));
                            work_hole[hole_idx] = 0;
                        }
                    }
                }
            }
        }

        Ok(image::imageops::crop_imm(&work_img, 0, 0, w, h).to_image())
    }

    fn run_tile(
        &self,
        work_img: &RgbImage,
        work_hole: &[u8],
        ww: u32,
        tx: u32,
        ty: u32,
    ) -> Result<Vec<f32>> {
        let plane = TILE_SIZE * TILE_SIZE;
        let mut img_chw = vec![0.0_f32; 3 * plane];
        let mut hole = vec![0.0_f32; plane];
        for ly in 0..TILE_SIZE {
            let wy = ty + ly as u32;
            for lx in 0..TILE_SIZE {
                let wx = tx + lx as u32;
                let idx = ly * TILE_SIZE + lx;
                let px = work_img.get_pixel(wx, wy).0;
                img_chw[idx] = px[0] as f32 / 255.0;
                img_chw[plane + idx] = px[1] as f32 / 255.0;
                img_chw[2 * plane + idx] = px[2] as f32 / 255.0;
                hole[idx] = if work_hole[(wy * ww + wx) as usize] > 0 {
                    1.0
                } else {
                    0.0
                };
            }
        }
        self.model.run_tile(&img_chw, &hole)
    }
}

fn any_hole_in_rect(work_hole: &[u8], ww: u32, x: u32, y: u32, w: u32, h: u32) -> bool {
    for ry in y..(y + h) {
        let row = (ry * ww) as usize;
        for rx in x..(x + w) {
            if work_hole[row + rx as usize] > 0 {
                return true;
            }
        }
    }
    false
}

fn axis_fits_tile(
    u1: u32,
    u2: u32,
    b1_1: u32,
    b1_2: u32,
    b2_1: u32,
    b2_2: u32,
    dim: u32,
    tile_size: u32,
    context_pad: u32,
) -> bool {
    let span = u2 - u1;
    if span > tile_size {
        return false;
    }
    let req_pad = context_pad.min(u1) + context_pad.min(dim.saturating_sub(u2));
    if span + req_pad <= tile_size {
        return true;
    }
    (u1 == b1_1 && u2 == b1_2) || (u1 == b2_1 && u2 == b2_2)
}

fn cluster_mask_for_fixed_tiles(
    work_hole: &[u8],
    w: u32,
    h: u32,
    tile_size: u32,
    context_pad: u32,
) -> Vec<[u32; 4]> {
    let mut hole_img = GrayImage::new(w, h);
    for (idx, p) in hole_img.pixels_mut().enumerate() {
        p.0[0] = if work_hole[idx] > 0 { 255 } else { 0 };
    }
    let labeled = connected_components(&hole_img, Connectivity::Eight, Luma([0]));
    let max_label = labeled.pixels().map(|p| p.0[0]).max().unwrap_or(0);
    if max_label == 0 {
        return Vec::new();
    }

    let mut boxes = vec![[u32::MAX, u32::MAX, 0, 0]; (max_label + 1) as usize];
    for y in 0..h {
        for x in 0..w {
            let label = labeled.get_pixel(x, y).0[0] as usize;
            if label == 0 {
                continue;
            }
            let b = &mut boxes[label];
            b[0] = b[0].min(x);
            b[1] = b[1].min(y);
            b[2] = b[2].max(x + 1);
            b[3] = b[3].max(y + 1);
        }
    }

    let mut single = Vec::new();
    let mut oversized = Vec::new();
    for b in boxes.into_iter().skip(1) {
        if b[0] >= b[2] || b[1] >= b[3] {
            continue;
        }
        if b[2] - b[0] <= tile_size && b[3] - b[1] <= tile_size {
            single.push(b);
        } else {
            oversized.push(b);
        }
    }

    single.sort_by_key(|b| {
        let area = ((b[2] - b[0]) as u64) * ((b[3] - b[1]) as u64);
        (std::cmp::Reverse(area), b[1] / 256, b[0])
    });

    let mut clusters: Vec<[u32; 4]> = Vec::new();
    for [bx1, by1, bx2, by2] in single {
        let mut best_idx = None;
        let mut best_area = u64::MAX;
        for (idx, c) in clusters.iter().enumerate() {
            let ux1 = c[0].min(bx1);
            let uy1 = c[1].min(by1);
            let ux2 = c[2].max(bx2);
            let uy2 = c[3].max(by2);
            if axis_fits_tile(ux1, ux2, c[0], c[2], bx1, bx2, w, tile_size, context_pad)
                && axis_fits_tile(uy1, uy2, c[1], c[3], by1, by2, h, tile_size, context_pad)
            {
                let u_area = ((ux2 - ux1) as u64) * ((uy2 - uy1) as u64);
                if u_area < best_area {
                    best_area = u_area;
                    best_idx = Some(idx);
                }
            }
        }
        if let Some(idx) = best_idx {
            let c = &mut clusters[idx];
            c[0] = c[0].min(bx1);
            c[1] = c[1].min(by1);
            c[2] = c[2].max(bx2);
            c[3] = c[3].max(by2);
        } else {
            clusters.push([bx1, by1, bx2, by2]);
        }
    }

    clusters.extend(oversized);
    clusters
}

fn tile_coords(start: u32, end: u32, tile_dim: u32, limit: u32, overlap: u32) -> Vec<u32> {
    if limit <= tile_dim {
        return vec![0];
    }
    if end.saturating_sub(start) <= tile_dim {
        let center = (start + end) / 2;
        return vec![center.saturating_sub(tile_dim / 2).min(limit - tile_dim)];
    }
    let stride = tile_dim.saturating_sub(overlap).max(64);
    let max_coord = limit - tile_dim;
    let stop = end.saturating_sub(tile_dim) + 1;
    let mut coords = Vec::new();
    let mut pos = start.min(max_coord);
    while pos < stop {
        coords.push(pos.min(max_coord));
        pos = pos.saturating_add(stride);
    }
    let last = end.saturating_sub(tile_dim).min(max_coord);
    if coords.last().copied() != Some(last) {
        coords.push(last);
    }
    coords.sort_unstable();
    coords.dedup();
    coords
}

fn feather_1d(
    dim: usize,
    ov_y: usize,
    ov_x: usize,
    fade_top: bool,
    fade_bottom: bool,
    fade_left: bool,
    fade_right: bool,
) -> (Vec<f32>, Vec<f32>) {
    let mut wy = vec![1.0_f32; dim];
    if ov_y > 1 && dim > ov_y {
        for i in 0..ov_y {
            let ramp = (0.5 * (1.0 - (PI * i as f32 / (ov_y - 1) as f32).cos())).max(1e-3);
            if fade_top {
                wy[i] = ramp;
            }
            if fade_bottom {
                wy[dim - 1 - i] = ramp;
            }
        }
    }
    let mut wx = vec![1.0_f32; dim];
    if ov_x > 1 && dim > ov_x {
        for i in 0..ov_x {
            let ramp = (0.5 * (1.0 - (PI * i as f32 / (ov_x - 1) as f32).cos())).max(1e-3);
            if fade_left {
                wx[i] = ramp;
            }
            if fade_right {
                wx[dim - 1 - i] = ramp;
            }
        }
    }
    (wy, wx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clusters_nearby_small_holes_into_one_tile() {
        let ww = 1024;
        let wh = 1024;
        let mut hole = vec![0_u8; (ww * wh) as usize];
        for y in 200..220 {
            for x in 200..220 {
                hole[(y * ww + x) as usize] = 1;
            }
        }
        for y in 300..320 {
            for x in 320..340 {
                hole[(y * ww + x) as usize] = 1;
            }
        }
        let clusters = cluster_mask_for_fixed_tiles(&hole, ww, wh, 512, 72);
        assert_eq!(clusters, vec![[200, 200, 340, 320]]);
    }

    #[test]
    #[ignore = "requires local model or Hugging Face download"]
    fn loads_and_runs_local_onnx() -> Result<()> {
        let path = std::path::Path::new(
            "/home/nopenope/Github/manga-image-translationsad/models/hayai-inpaint-nano/hayai_inpaint_nano_512.onnx",
        );
        let inpainter = HayaiInpaintNano::from_path(path)?;
        let img = RgbImage::from_pixel(256, 256, Rgb([255, 255, 255]));
        let mut mask = GrayImage::new(256, 256);
        for y in 100..140 {
            for x in 100..140 {
                mask.put_pixel(x, y, Luma([255]));
            }
        }
        let out = inpainter.inference(&img, &mask)?;
        assert_eq!(out.dimensions(), (256, 256));
        Ok(())
    }
}
