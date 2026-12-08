use std::path::Path;

use anyhow::{Context, Result, bail};
use tract_onnx::prelude::*;

pub(super) const TILE_SIZE: usize = 512;
const CHANNELS: usize = 3;
const INPUT_LEN: usize = CHANNELS * TILE_SIZE * TILE_SIZE;
const MASK_LEN: usize = TILE_SIZE * TILE_SIZE;

type Runnable = std::sync::Arc<TypedRunnableModel>;

#[derive(Debug)]
pub(super) struct Model {
    plan: Runnable,
    img_first: bool,
}

impl Model {
    pub(super) fn load(path: impl AsRef<Path>) -> Result<Self> {
        let model = tract_onnx::onnx()
            .model_for_path(path.as_ref())
            .with_context(|| format!("failed to load ONNX model {}", path.as_ref().display()))?
            .with_input_fact(
                0,
                InferenceFact::dt_shape(f32::datum_type(), tvec!(1, 3, TILE_SIZE, TILE_SIZE)),
            )?
            .with_input_fact(
                1,
                InferenceFact::dt_shape(f32::datum_type(), tvec!(1, 1, TILE_SIZE, TILE_SIZE)),
            )?;

        let img_first = match model.input_outlets()? {
            [first, _second] => model.node(first.node).name != "hole_mask",
            other => bail!("expected 2 ONNX inputs, got {}", other.len()),
        };

        let plan = model
            .into_optimized()
            .context("failed to optimize Hayai Inpaint Nano graph")?
            .into_runnable()
            .context("failed to compile Hayai Inpaint Nano plan")?;

        Ok(Self { plan, img_first })
    }

    /// Runs one 512x512 CHW `[0, 1]` tile pass and returns HWC f32 `[0, 255]`.
    pub(super) fn run_tile(&self, img_chw: &[f32], hole_mask: &[f32]) -> Result<Vec<f32>> {
        debug_assert_eq!(img_chw.len(), INPUT_LEN);
        debug_assert_eq!(hole_mask.len(), MASK_LEN);

        let img_tensor = Tensor::from_shape(&[1, CHANNELS, TILE_SIZE, TILE_SIZE], img_chw)?;
        let mask_tensor = Tensor::from_shape(&[1, 1, TILE_SIZE, TILE_SIZE], hole_mask)?;
        let inputs = if self.img_first {
            tvec!(img_tensor.into(), mask_tensor.into())
        } else {
            tvec!(mask_tensor.into(), img_tensor.into())
        };

        let outputs = self.plan.run(inputs)?;
        let view = outputs[0].to_plain_array_view::<f32>()?;
        let slice = view
            .as_slice()
            .context("ONNX output tensor is not contiguous")?;
        if slice.len() != INPUT_LEN {
            bail!(
                "unexpected ONNX output length {} (expected {})",
                slice.len(),
                INPUT_LEN
            );
        }

        let mut hwc = vec![0.0_f32; MASK_LEN * CHANNELS];
        for i in 0..MASK_LEN {
            hwc[i * 3] = (slice[i] * 255.0).clamp(0.0, 255.0);
            hwc[i * 3 + 1] = (slice[MASK_LEN + i] * 255.0).clamp(0.0, 255.0);
            hwc[i * 3 + 2] = (slice[2 * MASK_LEN + i] * 255.0).clamp(0.0, 255.0);
        }
        Ok(hwc)
    }
}
