use std::path::PathBuf;

use image::RgbImage;

/// How the VAE lays out its latents; unset, sd.cpp reads it from the model.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VaeFormat {
    Flux2,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SampleMethod {
    Euler,
}

/// A model's files and Koharu's settings for it, set one by one as
/// `OpenOptions` is. Whatever is left unset keeps sd.cpp's own default.
#[derive(Clone, Debug)]
pub struct ContextParams {
    pub(crate) diffusion_model: PathBuf,
    pub(crate) llm: Option<PathBuf>,
    pub(crate) llm_vision: Option<PathBuf>,
    pub(crate) vae: Option<PathBuf>,
    pub(crate) vae_format: Option<VaeFormat>,
    pub(crate) device: Option<String>,
    pub(crate) mmap: bool,
    pub(crate) int8: bool,
    pub(crate) flash_attention: Option<bool>,
}

impl ContextParams {
    /// The model whose denoiser is `diffusion_model`.
    pub fn new(diffusion_model: impl Into<PathBuf>) -> Self {
        Self {
            diffusion_model: diffusion_model.into(),
            llm: None,
            llm_vision: None,
            vae: None,
            vae_format: None,
            device: None,
            mmap: false,
            int8: false,
            flash_attention: None,
        }
    }

    /// The language model that encodes the prompt.
    pub fn llm(mut self, path: impl Into<PathBuf>) -> Self {
        self.llm = Some(path.into());
        self
    }

    /// The text encoder's vision projector, for a model whose text encoder
    /// reads its condition images, such as Qwen-Image 2.1's Qwen3-VL.
    pub fn llm_vision(mut self, path: impl Into<PathBuf>) -> Self {
        self.llm_vision = Some(path.into());
        self
    }

    pub fn vae(mut self, path: impl Into<PathBuf>) -> Self {
        self.vae = Some(path.into());
        self
    }

    pub fn vae_format(mut self, format: VaeFormat) -> Self {
        self.vae_format = Some(format);
        self
    }

    /// The device to run on, by its ggml name, such as `CUDA0`.
    pub fn device(mut self, name: impl Into<String>) -> Self {
        self.device = Some(name.into());
        self
    }

    /// Memory-maps the weight files instead of reading them in.
    pub fn mmap(mut self, mmap: bool) -> Self {
        self.mmap = mmap;
        self
    }

    /// Runs the denoiser's linear layers in INT8: sd.cpp requantizes the
    /// weights it can, with one scale per output channel, on CUDA, HIP, MUSA,
    /// and Vulkan. Elsewhere, and for a layer it can't, they run as stored.
    pub fn int8(mut self, int8: bool) -> Self {
        self.int8 = int8;
        self
    }

    /// Runs attention as one fused kernel where the backend has one, or as a
    /// multiply, a softmax and a multiply, in every module. Unset, sd.cpp
    /// turns it on for the CPU and for GPUs it knows have matrix cores, and
    /// elsewhere only if it is 5% faster on two small shapes it times as the
    /// model loads.
    pub fn flash_attention(mut self, flash_attention: bool) -> Self {
        self.flash_attention = Some(flash_attention);
        self
    }
}

/// One generation, set one by one as `OpenOptions` is. Whatever is left unset
/// keeps sd.cpp's own default.
#[derive(Clone, Debug)]
pub struct ImageParams {
    pub(crate) prompt: String,
    pub(crate) negative_prompt: String,
    pub(crate) size: Option<(u32, u32)>,
    pub(crate) references: Vec<RgbImage>,
    pub(crate) cfg: Option<f32>,
    pub(crate) flow_shift: Option<f32>,
    pub(crate) sample_method: Option<SampleMethod>,
    pub(crate) steps: Option<u32>,
    pub(crate) sigmas: Vec<f32>,
    pub(crate) vae_tile: Option<u32>,
    pub(crate) seed: Option<i64>,
    pub(crate) count: Option<u32>,
}

impl ImageParams {
    /// Images of `prompt`.
    pub fn new(prompt: impl Into<String>) -> Self {
        Self {
            prompt: prompt.into(),
            negative_prompt: String::new(),
            size: None,
            references: Vec::new(),
            cfg: None,
            flow_shift: None,
            sample_method: None,
            steps: None,
            sigmas: Vec::new(),
            vae_tile: None,
            seed: None,
            count: None,
        }
    }

    /// What to steer away from, with classifier-free guidance.
    pub fn negative_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.negative_prompt = prompt.into();
        self
    }

    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.size = Some((width, height));
        self
    }

    /// The images the model edits or draws from.
    pub fn references(mut self, images: Vec<RgbImage>) -> Self {
        self.references = images;
        self
    }

    /// Classifier-free guidance on the text.
    pub fn cfg(mut self, scale: f32) -> Self {
        self.cfg = Some(scale);
        self
    }

    /// The flow-matching time shift; unset keeps the model's own.
    pub fn flow_shift(mut self, shift: f32) -> Self {
        self.flow_shift = Some(shift);
        self
    }

    pub fn sample_method(mut self, method: SampleMethod) -> Self {
        self.sample_method = Some(method);
        self
    }

    pub fn steps(mut self, steps: u32) -> Self {
        self.steps = Some(steps);
        self
    }

    /// The noise levels to step through, ending in zero, in place of the
    /// scheduler's own.
    pub fn sigmas(mut self, sigmas: &[f32]) -> Self {
        self.sigmas = sigmas.to_vec();
        self
    }

    /// Encodes and decodes in square tiles this many pixels a side, which
    /// takes less memory; unset runs the VAE whole.
    pub fn vae_tile(mut self, side: u32) -> Self {
        self.vae_tile = Some(side);
        self
    }

    /// sd.cpp's seed; -1 picks one at random.
    pub fn seed(mut self, seed: i64) -> Self {
        self.seed = Some(seed);
        self
    }

    /// How many images to generate.
    pub fn count(mut self, count: u32) -> Self {
        self.count = Some(count);
        self
    }
}
