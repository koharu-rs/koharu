# koharu-diffusion

stable-diffusion.cpp for Koharu's diffusion models.

A safe Rust layer over stable-diffusion.cpp's image generation [sd.cpp]: load
a model, then generate images from a prompt, an image to start from, a mask,
and reference images. The links are under [Sources](#sources).

## Goal

Koharu's diffusion models run on sd.cpp as sd.cpp runs them, so a model that
works in sd.cpp's own command line works here, with the same results. This
crate adds safety, not behaviour.

## 1. Model

| Part | Model | Cite |
|---|---|---|
| parameters | built by chained setters, as Rust's `OpenOptions` is, and set by key on sd.cpp's option objects, so anything left unset is what sd.cpp would use; only the options Koharu's models use are named | sd.cpp's option keys [sd.cpp C API], `std::fs::OpenOptions` [Rust std] |
| loading | a model's files are probed when it loads, so one that can't make images fails then; its weights are read in when a generation first needs them, as far as free memory holds, so a model that doesn't fit fails on its first generation | sd.cpp's context creation and `eager_load` [sd.cpp C API] |
| placing weights | sd.cpp fits the weights into the device's free memory itself, then system memory | |
| kernels | sd.cpp picks flash attention and direct convolution for each module and backend, unless a model forces flash attention on or off for all its modules, as sd.cpp's `--flash-attn` does, where sd.cpp's pick is measured to be slower | sd.cpp's automatic selection [sd.cpp backends] |
| a schedule | a model whose checkpoint saves its own noise levels steps through them, in place of a step count | sd.cpp's custom sigmas [sd.cpp C API] |
| stopping | a canceller stops a generation under way, or waiting for its turn, from another thread | `sd_cancel_generation` [sd.cpp header] |
| turns | loading, generating, and freeing a model each take a turn on the device, as koharu-runtime gives them | |
| prompts | sd.cpp keeps its last few prompts' encodings, so a prompt used again isn't encoded again | |
| a model | one generation at a time per context: a context can be shared between threads, and sd.cpp fails a generation started while another runs as busy | sd.cpp's `GenerationRun` [sd.cpp] |
| images | inputs are copied into sd.cpp's tensors; outputs are copied out of its result, which sd.cpp frees, so the C runtime that made them frees them | sd.cpp's tensors and results [sd.cpp C API] |
| logs | sd.cpp's log goes to `tracing` under `stable-diffusion.cpp` from the first model loaded, since sd.cpp keeps one log callback for the process; nothing from it unwinds into C | |
| errors | one type for each operation, loading, generating, and setting an option, as koharu-llama has; a status sd.cpp fails a call with is its own variant, with the reason sd.cpp gives for it, or for a generation that fails partway, whose reason only points to sd.cpp's log, what sd.cpp warned of and failed on as it ran | sd.cpp's `sd_status_t` and `sd_get_last_error` [sd.cpp header] |

## Sources

Read in December 2026.

- [sd.cpp], [sd.cpp header], [sd.cpp C API], [sd.cpp backends], [Rust std]

[sd.cpp]: https://github.com/leejet/stable-diffusion.cpp
[sd.cpp header]: https://github.com/leejet/stable-diffusion.cpp/blob/ca21536/include/stable-diffusion.h
[sd.cpp C API]: https://github.com/leejet/stable-diffusion.cpp/blob/ca21536/docs/guides/c_api.md
[sd.cpp backends]: https://github.com/leejet/stable-diffusion.cpp/blob/ca21536/docs/guides/backend.md
[Rust std]: https://doc.rust-lang.org/std/fs/struct.OpenOptions.html
