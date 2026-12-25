# koharu-runtime

Gets a machine ready to run models.

It picks the GPU models run on, downloads and opens the native libraries that
run on it, and fetches model files. Everything is pinned to a version and kept
in one store, so once it's downloaded, nothing goes over the network again.
Where it follows an established product, it cites it; the links are under
[Sources](#sources).

## Goal

The first launch downloads what this machine needs, and every later launch
runs from disk. A model runs on the same library builds on every machine of a
kind, so a result on one machine is the result on another.

## 1. The device

One GPU runs every model, the best this machine has. The models share its
memory, so splitting them across GPUs would make whether they fit depend on
which ran first. GPUs rank:

| Rank | GPU |
|---|---|
| 1 | Metal, or a discrete NVIDIA GPU |
| 2 | a discrete AMD GPU |
| 3 | an integrated NVIDIA GPU |
| 4 | an integrated AMD GPU |
| 5 | Vulkan |

Within a rank, more memory wins, then a newer CUDA architecture. If the best
GPU can't be used, starting fails rather than falling back to the next, so a
model never runs somewhere the user didn't expect. llama.cpp must list the GPU
too, so a Vulkan loader without a Vulkan device doesn't count. libtorch has no
Vulkan build, so on Vulkan its models run on the CPU.

On CUDA, llama.cpp and stable-diffusion.cpp take turns, and on ROCm libtorch
does too. llama.cpp captures what it runs there as a graph, and a call that
waits for the whole GPU meanwhile is invalid and ends the capture too [CUDA
graphs]; ggml stops the process at either. libtorch makes none on CUDA, so its
models run beside a translation there, but on ROCm through 10.2 even a
synchronous copy counts as one [ROCm capture]. A library with a long piece of
work hands the GPU over after five seconds when another waits for it. Metal and
Vulkan have no graphs, so there the libraries run side by side.

## 2. Packages

| Package | From | Needed for |
|---|---|---|
| CUDA | NVIDIA's wheels on PyPI | an NVIDIA GPU |
| ROCm | AMD's wheels, from TheRock [TheRock] | an AMD GPU |
| libtorch, and Koharu's C shim to it | the koharu-rs/torch releases | every GPU |
| llama.cpp | the koharu-rs/llama releases | every GPU |
| stable-diffusion.cpp | the koharu-rs/diffusion releases | every GPU |

- **Pinned.** Each package's version is a constant: the `-sys` crate's for
  Koharu's own builds, the runtime's for NVIDIA's and AMD's. Koharu's builds are
  one archive per platform and GPU backend.
- **All or nothing.** Every package downloads before any opens, so a failed
  download leaves nothing half loaded.
- **Open for good.** The libraries stay open for the life of the process, in
  the order each needs the ones before it.

Antigravity's CLI comes from Google's releases, pinned too, but no GPU needs it:
it's a program, downloaded as the user signs in to it without one of their own.
The desktop pets come from the koharu-rs/pets releases the same way, once the
first one comes out.

## 3. The store

| Part | Model | Cite |
|---|---|---|
| place | the `store` folder beside the program in Windows release builds, where setup installs Koharu, unless the user can't write there, as in a per-machine install under Program Files; the system cache folder's `koharu/store` otherwise, which is a per-user install's store too | Clip Studio Paint keeps its user data in `AppData` wherever its program is installed [Clip Studio Paint user data] |
| packages | a folder per package, per version, per platform and backend | |
| models | Hugging Face repositories at a pinned commit, laid out as Hugging Face's own cache lays them out, by repository and commit snapshot, so a newer commit never mixes into an older one | the `huggingface_hub` cache's `snapshots` by revision [HF cache] |
| writing | into a staging folder on the same disk, validated, then renamed into place, so nothing is ever half written; a lock other processes respect holds off a second download of the same thing | |
| clearing | once a start has loaded its packages, every other version of them goes, in the background; models stay | |

A version another running Koharu has open can't be removed, so it stays until
a later start.

## 4. Transfers

- **Ranges.** A file downloads in ranges over several connections when the
  server takes ranges, and as one stream otherwise. Each retries a few times,
  backing off.
- **Model files** come through Hugging Face's own client at the pinned commit,
  one after another, each as one stream. The client retries a request, waiting
  up to 15 seconds in all, and a file that breaks off starts over a few times.
- **Progress.** Every transfer's state goes to whoever is listening, which the
  app shows as its list of downloads.

## 5. Staying awake

While a transfer or a run of models goes on, the computer doesn't sleep for
being idle, as HandBrake keeps it awake while it encodes [HandBrake sleep]. The
screen can still turn off.

## Sources

Read in November and December 2026.

- [HF cache], [TheRock], [Clip Studio Paint user data], [CUDA graphs],
  [ROCm capture]
- [HandBrake sleep]

[HF cache]: https://huggingface.co/docs/huggingface_hub/guides/manage-cache
[Clip Studio Paint user data]: https://support.clip-studio.com/en-us/faq/articles/20210039
[TheRock]: https://github.com/ROCm/TheRock
[CUDA graphs]: https://docs.nvidia.com/cuda/cuda-programming-guide/04-special-topics/cuda-graphs.html
[ROCm capture]: https://github.com/ROCm/rocm-systems/pull/14449
[HandBrake sleep]: https://github.com/HandBrake/HandBrake/blob/9312990ada0c55f466d15a0732830a6eb5556c75/win/CS/HandBrakeWPF/Utilities/Win32.cs#L118-L132
