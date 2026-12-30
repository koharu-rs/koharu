//! Loading a model into the device's free memory, and the llama.cpp context
//! its sequences decode in.

use std::{
    ffi::CString,
    num::NonZeroU32,
    path::Path,
    pin::Pin,
    sync::{Mutex, OnceLock, PoisonError},
};

use anyhow::{Context, Result, ensure};
use koharu_llama::{
    context::params::{LlamaContextParams, LlamaContextType},
    gguf::GgufContext,
    llama_backend::LlamaBackend,
    model::{LlamaModel, params::LlamaModelParams},
    mtmd::{MtmdContext, MtmdContextParams},
    speculative::{MtpSpeculative, MtpSpeculativeParams},
};
use koharu_llama_sys::GGML_LOG_LEVEL_WARN;

use super::{Decoder, Files};
use crate::local::Size;

/// The free device memory a load leaves, and the least context a sequence is
/// fitted down to: llama.cpp's defaults for `--fit`.
const MARGIN: u64 = 1 << 30;
const MIN_CONTEXT: u32 = 4096;

fn backend() -> Result<&'static LlamaBackend> {
    static BACKEND: OnceLock<LlamaBackend> = OnceLock::new();
    if let Some(backend) = BACKEND.get() {
        return Ok(backend);
    }
    koharu_llama::send_logs_to_tracing(koharu_llama::LogOptions::default());
    let backend = LlamaBackend::init().context("couldn't start llama.cpp")?;
    Ok(BACKEND.get_or_init(|| backend))
}

/// The model, loaded to fit, and the `size` it fits.
pub(super) fn model(files: &Files, size: Size) -> Result<(LlamaModel, Size)> {
    let (params, context) = fit(files, size)?;
    let model = LlamaModel::load_from_file(backend()?, &files.model, &params)
        .with_context(|| format!("couldn't load {}", files.model.display()))?;
    Ok((model, Size { context, ..size }))
}

/// Fits the model to the device's free memory, and answers how it should load
/// and the context each sequence gets. Fit leaves alone a context and a layer
/// count the caller sets (common/fit.cpp), so it gets neither: it measures from
/// the model's trained context, reduces that, then moves layers to system
/// memory, and the sequences keep to `size` below what it allows.
fn fit(files: &Files, size: Size) -> Result<(Pin<Box<LlamaModelParams>>, u32)> {
    // Fit swaps llama.cpp's global logger while it runs.
    static FITTING: Mutex<()> = Mutex::new(());
    backend()?;
    // A model's multi-token-prediction layers load with it, for its drafter.
    let mut params = Box::pin(
        LlamaModelParams::default()
            .with_devices(&[files.device.index])?
            .with_load_mtp(true),
    );
    let mut context = context_params(size, None, None);
    // Fit doesn't count the projector.
    let projector = match &files.projector {
        Some(projector) => fs_err::metadata(projector)?.len(),
        None => 0,
    };
    let mut margins = vec![(MARGIN + projector) as usize; koharu_llama::max_devices()];
    let path = files
        .model
        .to_str()
        .with_context(|| format!("{} has no UTF-8 path", files.model.display()))?;
    let path = CString::new(path)?;
    let fitted = {
        let _fitting = FITTING.lock().unwrap_or_else(PoisonError::into_inner);
        params.as_mut().fit_params(
            &path,
            &mut context,
            &mut margins,
            MIN_CONTEXT.min(size.context),
            GGML_LOG_LEVEL_WARN,
        )
    }
    .with_context(|| format!("{} doesn't fit in free memory", files.model.display()))?;
    let context = fitted
        .n_ctx
        .min(size.sequences.saturating_mul(size.context))
        / size.sequences;
    ensure!(context > 0, "{} got no context", files.model.display());
    Ok((params, context))
}

/// The vision projector at `path`, which must read images.
pub(super) fn projector(model: &LlamaModel, path: &Path) -> Result<MtmdContext> {
    let utf8 = path.to_str().context("the projector's path isn't UTF-8")?;
    let mtmd = MtmdContext::init_from_file(
        utf8,
        model,
        &MtmdContextParams {
            use_gpu: true,
            print_timings: false,
            ..MtmdContextParams::default()
        },
    )
    .with_context(|| format!("couldn't load {}", path.display()))?;
    ensure!(mtmd.support_vision(), "{} reads no images", path.display());
    Ok(mtmd)
}

/// The context the sequences decode in, and the `size` it holds. Fit counted
/// the model and a plain context, not the drafter's context, the target's
/// snapshots, or a non-causal projector's larger micro-batch. A context that
/// leaves less than the margin free is made again with fewer tokens, the
/// shortfall's share of what the contexts took, down to fit's least.
pub(super) fn context<'m>(
    model: &'m LlamaModel,
    files: &Files,
    mut size: Size,
    mtmd: Option<&MtmdContext>,
) -> Result<(Decoder<'m>, Size)> {
    let least = MIN_CONTEXT.min(size.context);
    let before = files.device.memory().free;
    loop {
        let decoder = decoder(model, files, size, mtmd)?;
        let free = files.device.memory().free;
        let short = MARGIN.saturating_sub(free);
        if short == 0 || size.context == least {
            return Ok((decoder, size));
        }
        let taken = before.saturating_sub(free).max(1);
        let kept = u64::from(size.context) * taken.saturating_sub(short) / taken;
        size.context = (kept as u32).max(least);
        tracing::info!(
            "{} MiB left free, making the context again at {} tokens a sequence",
            free >> 20,
            size.context
        );
    }
}

/// The context for every sequence of `size`, with the drafter of its
/// multi-token-prediction layers over it when it has them, as llama-server
/// makes one (`common_speculative_init_result`, common/speculative.cpp at
/// b12914): a context of the MTP type that shares the target's memory, holds
/// as many tokens, and outputs one token a step; the target keeps as many
/// recurrent-state snapshots as a draft holds tokens, to roll back the ones
/// rejected (`need_n_rs_seq`, common/common.h), and outputs a draft's tokens
/// with its own, to verify them (`common_speculative_get_output_limits`,
/// common/speculative.cpp).
fn decoder<'m>(
    model: &'m LlamaModel,
    files: &Files,
    size: Size,
    mtmd: Option<&MtmdContext>,
) -> Result<Decoder<'m>> {
    // An image decoded with non-causal attention must fit in one micro-batch.
    let non_causal = mtmd.is_some_and(MtmdContext::decode_use_non_causal);
    let params = context_params(
        size,
        Some(size.sequences * size.context),
        non_causal.then_some(batch_size(size)),
    );
    let drafts = MtpSpeculativeParams::default();
    if !drafted(model, files, size) {
        let target = model
            .new_context(backend()?, params)
            .context("couldn't create the llama.cpp context")?;
        return Ok(Decoder::Plain(target));
    }
    let target = model
        .new_context(
            backend()?,
            params
                .clone()
                .with_n_rs_seq(drafts.n_max as u32)
                .with_n_outputs_max(1 + drafts.n_max as u32),
        )
        .context("couldn't create the llama.cpp context")?;
    let draft = params
        .with_context_type(LlamaContextType::Mtp)
        .with_n_rs_seq(0)
        .with_n_outputs_max(1)
        .with_n_outputs_max_per_seq(1);
    // Fit sized the target alone, as llama.cpp's fit of a second model
    // (`common_fit_extra_model`) isn't one the wrapper's callers can build;
    // `context` makes room for the draft afterward. Drafting only saves time,
    // so a draft context that can't be made decodes a token at a time.
    let draft = match model.new_context_with_ctx_other(backend()?, draft, &target) {
        Ok(draft) => draft,
        Err(error) => {
            tracing::warn!("decoding without drafting, no MTP draft context: {error}");
            return Ok(Decoder::Plain(target));
        }
    };
    let drafter = MtpSpeculative::new(target, draft, drafts)
        .context("couldn't start drafting with the MTP layers")?;
    Ok(Decoder::Drafted(Box::new(drafter)))
}

/// Whether the model drafts with multi-token-prediction layers: it declares
/// them and its file holds the first one's projection, which a trunk-only
/// file declares without (`nextn_flags` in src/llama-model.cpp at b12914),
/// and it decodes one sequence, the drafter's only one.
fn drafted(model: &LlamaModel, files: &Files, size: Size) -> bool {
    let projection = format!("blk.{}.nextn.eh_proj.weight", model.n_layer());
    size.sequences == 1
        && model.n_layer_nextn() > 0
        && GgufContext::from_file(&files.model)
            .is_some_and(|gguf| gguf.find_tensor(&projection) >= 0)
}

/// The batch a context decodes in: every running sequence decodes one token per
/// step.
pub(super) fn batch_size(size: Size) -> usize {
    (size.context as usize)
        .min(2048)
        .max(size.sequences as usize)
}

/// A context for `size`. Separate KV streams, so each sequence holds its own
/// tokens; a whole context of `None` is for fit to choose. A layer that attends
/// to a sliding window keeps that window, as llama.cpp's own tools have it
/// (common/common.h), where its library keeps the whole context by default.
/// A decode outputs a token a sequence, and the context reserves memory for as
/// many, as llama-server does (`server_output_limits`,
/// tools/server/server-context.cpp), where the library reserves a micro-batch
/// of outputs by default, each the vocabulary's logits.
/// The CPU's share of a model runs on a thread per physical core, as those
/// tools pick (`cpu_get_num_math`, common/common.cpp), where the library leaves
/// a placeholder 4 (`GGML_DEFAULT_N_THREADS`). Prompts and replies alike stop
/// at 8: each token of a reply reads every weight, so past about 8 threads more
/// of them only compete for the same memory and decode slower. A Mac's count
/// includes its efficiency cores, which the tools leave out
/// (`hw.perflevel0.physicalcpu`).
fn context_params(size: Size, context: Option<u32>, n_ubatch: Option<usize>) -> LlamaContextParams {
    let n_batch = batch_size(size);
    let threads = num_cpus::get_physical().min(8) as i32;
    LlamaContextParams::default()
        .with_n_ctx(context.and_then(NonZeroU32::new))
        .with_n_seq_max(size.sequences)
        .with_kv_unified(false)
        .with_swa_full(false)
        .with_n_batch(n_batch as u32)
        .with_n_ubatch(n_ubatch.unwrap_or_else(|| n_batch.min(512)) as u32)
        .with_n_outputs_max(size.sequences)
        .with_n_threads(threads)
        .with_n_threads_batch(threads)
}
