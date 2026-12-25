use std::{
    cell::RefCell,
    ffi::{CStr, c_char, c_void},
    ptr::{self, NonNull},
    slice,
    sync::{
        Arc, Once,
        atomic::{AtomicBool, Ordering},
    },
};

use image::{DynamicImage, RgbImage, RgbaImage};
use koharu_diffusion_sys as sys;
use koharu_runtime::{Library, Turn};

use crate::{ContextParams, GenerateError, ImageParams, LoadError, StatusError, options::Options};

/// sd.cpp's log goes to `tracing` from the first model loaded on: sd.cpp
/// keeps one log callback for the process.
static LOG: Once = Once::new();

thread_local! {
    /// What sd.cpp warned of or failed on during this thread's generation.
    static LOGGED: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

/// A loaded model. sd.cpp keeps its last few prompt encodings
/// (`conditioning_cache_size`, 4 by default), so the same prompt for every
/// crop is encoded once.
#[derive(Debug)]
pub struct Context {
    context: Arc<Raw>,
}

/// Stops the generation its model is running or waiting to run, from any
/// thread.
#[derive(Clone, Debug)]
pub struct Canceller(Arc<Raw>);

/// sd.cpp's context, freed once neither its model nor a canceller holds it.
#[derive(Debug)]
struct Raw {
    pointer: NonNull<sys::sd_ctx_t>,
    /// A stop, which sd.cpp forgets as a generation starts.
    stopped: AtomicBool,
}

// sd.cpp runs one call at a time on a context, refusing another as busy
// (`GenerationRun` takes the context's mutex with `try_to_lock`), and a
// canceller only sets its atomic cancel flag, so the context may be shared
// between threads.
unsafe impl Send for Raw {}
unsafe impl Sync for Raw {}

impl Drop for Raw {
    fn drop(&mut self) {
        let _turn = Turn::take(Library::Ggml);
        unsafe { sys::sd_ctx_free(self.pointer.as_ptr()) };
    }
}

impl Canceller {
    /// Stops the model's generation as soon as sd.cpp can, or before it starts
    /// when its turn hasn't come, which then fails as cancelled.
    pub fn cancel(&self) {
        self.0.stopped.store(true, Ordering::Relaxed);
        unsafe { sys::sd_cancel_generation(self.0.pointer.as_ptr(), sys::SD_CANCEL_ALL) };
    }
}

impl Context {
    pub fn canceller(&self) -> Canceller {
        Canceller(Arc::clone(&self.context))
    }

    /// The model `params` names. sd.cpp reads its files' metadata now and
    /// its weights when a generation first needs them.
    pub fn load(params: &ContextParams) -> Result<Self, LoadError> {
        // On the thread that logs, not sd.cpp's output thread: `LOGGED` keeps
        // what the generating thread logged.
        LOG.call_once(|| unsafe { sys::sd_set_log_callback(Some(log), ptr::null_mut(), false) });
        let options = Options::context().ok_or(LoadError::NullResult)?;
        options.set("diffusion_model_path", params.diffusion_model.as_path())?;
        options.set("vae_path", params.vae.as_deref())?;
        options.set("llm_path", params.llm.as_deref())?;
        options.set("llm_vision_path", params.llm_vision.as_deref())?;
        options.set("vae_format", params.vae_format)?;
        options.set("backend", params.device.as_deref())?;
        options.set("enable_mmap", params.mmap)?;
        options.set("linear_type", params.int8.then_some("diffusion=i8"))?;
        // A model's weights are read in when a generation first needs it, as
        // far as free memory holds, rather than as each step needs them.
        options.set("eager_load", true)?;

        let mut context = ptr::null_mut();
        let status = {
            let _turn = Turn::take(Library::Ggml);
            unsafe { sys::sd_ctx_create(options.as_ptr(), &mut context) }
        };
        if status != sys::SD_STATUS_OK {
            return Err(StatusError::last(status).into());
        }
        let context = Self {
            context: Arc::new(Raw {
                pointer: NonNull::new(context).ok_or(LoadError::NullResult)?,
                stopped: AtomicBool::new(false),
            }),
        };
        if !unsafe { sys::sd_ctx_supports_image_generation(context.context.pointer.as_ptr()) } {
            return Err(LoadError::NoImages);
        }
        Ok(context)
    }

    /// The images generated, RGB or RGBA as the model makes them. sd.cpp
    /// runs one generation at a time on a model, and fails another started
    /// meanwhile as busy.
    pub fn generate(&self, params: &ImageParams) -> Result<Vec<DynamicImage>, GenerateError> {
        self.context.stopped.store(false, Ordering::Relaxed);
        let options = Options::image().ok_or(GenerateError::NullResult)?;
        options.set("prompt", params.prompt.as_str())?;
        options.set("negative_prompt", params.negative_prompt.as_str())?;
        options.set("width", params.size.map(|(width, _)| width))?;
        options.set("height", params.size.map(|(_, height)| height))?;
        options.set("ref_images", params.references.as_slice())?;
        options.set("sample.guidance.txt_cfg", params.cfg)?;
        options.set("sample.flow_shift", params.flow_shift)?;
        options.set("sample.method", params.sample_method)?;
        options.set("sample.steps", params.steps)?;
        options.set("sample.sigmas", params.sigmas.as_slice())?;
        options.set("loras", params.loras.as_slice())?;
        options.set("seed", params.seed)?;
        options.set("batch_count", params.count)?;
        options.set("vae_tiling.enabled", params.vae_tile.map(|_| true))?;
        options.set("vae_tiling.tile_size_w", params.vae_tile)?;
        options.set("vae_tiling.tile_size_h", params.vae_tile)?;

        let _turn = Turn::take(Library::Ggml);
        if self.context.stopped.load(Ordering::Relaxed) {
            return Err(StatusError::Cancelled("stopped before its turn".to_owned()).into());
        }
        let mut result = ptr::null_mut();
        LOGGED.set(Some(Vec::new()));
        let status = unsafe {
            sys::sd_generate_image(self.context.pointer.as_ptr(), options.as_ptr(), &mut result)
        };
        let logged = LOGGED.take().unwrap_or_default();
        match status {
            sys::SD_STATUS_OK => {}
            // sd.cpp's own reason for a generation that failed partway names
            // only the step that failed, such as encoding the prompt, so what
            // it logged as the call ran is the reason, such as the memory the
            // step needed.
            sys::SD_STATUS_GENERATION_FAILED if !logged.is_empty() => {
                return Err(StatusError::GenerationFailed(logged.join("; ")).into());
            }
            status => return Err(StatusError::last(status).into()),
        }
        Generated(NonNull::new(result).ok_or(GenerateError::NullResult)?).images()
    }
}

/// A generation's result, which owns its images until it's freed.
struct Generated(NonNull<sys::sd_result_t>);

impl Generated {
    /// Its images, copied out.
    fn images(&self) -> Result<Vec<DynamicImage>, GenerateError> {
        let count = unsafe { sys::sd_result_get_image_count(self.0.as_ptr()) };
        if count == 0 {
            return Err(GenerateError::Output);
        }
        (0..count)
            .map(|index| {
                copied(unsafe { sys::sd_result_get_image(self.0.as_ptr(), index) })
                    .ok_or(GenerateError::Output)
            })
            .collect()
    }
}

impl Drop for Generated {
    fn drop(&mut self) {
        unsafe { sys::sd_result_free(self.0.as_ptr()) };
    }
}

/// A result's image, copied out; `None` when it isn't the `[channels, width,
/// height]` RGB or RGBA image sd.cpp makes.
fn copied(tensor: *const sys::sd_tensor_t) -> Option<DynamicImage> {
    if tensor.is_null()
        || unsafe { sys::sd_tensor_type(tensor) } != sys::SD_TENSOR_U8 as sys::sd_tensor_type_t
        || unsafe { sys::sd_tensor_rank(tensor) } != 3
    {
        return None;
    }
    let [channels, width, height] =
        [0, 1, 2].map(|axis| u32::try_from(unsafe { sys::sd_tensor_dim(tensor, axis) }).ok());
    let (channels, width, height) = (channels?, width?, height?);
    let data = unsafe { sys::sd_tensor_data(tensor) }.cast::<u8>();
    if data.is_null() {
        return None;
    }
    let length = unsafe { sys::sd_tensor_byte_size(tensor) };
    let pixels = unsafe { slice::from_raw_parts(data, length) }.to_vec();
    match channels {
        3 => RgbImage::from_raw(width, height, pixels).map(DynamicImage::ImageRgb8),
        4 => RgbaImage::from_raw(width, height, pixels).map(DynamicImage::ImageRgba8),
        _ => None,
    }
}

unsafe extern "C" fn log(level: sys::sd_log_level_t, text: *const c_char, _: *mut c_void) {
    // A panic never unwinds into C.
    let _ = std::panic::catch_unwind(|| {
        if text.is_null() {
            return;
        }
        let text = unsafe { CStr::from_ptr(text) }.to_string_lossy();
        let text = text.trim_end();
        if matches!(level, sys::SD_LOG_ERROR | sys::SD_LOG_WARN) {
            LOGGED.with_borrow_mut(|logged| {
                if let Some(logged) = logged {
                    logged.push(text.to_owned());
                }
            });
        }
        match level {
            sys::SD_LOG_ERROR => tracing::error!(target: "stable-diffusion.cpp", "{text}"),
            sys::SD_LOG_WARN => tracing::warn!(target: "stable-diffusion.cpp", "{text}"),
            sys::SD_LOG_INFO => tracing::info!(target: "stable-diffusion.cpp", "{text}"),
            _ => tracing::debug!(target: "stable-diffusion.cpp", "{text}"),
        }
    });
}
