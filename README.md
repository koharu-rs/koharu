<h1 align="center">Koharu</h1>

<p align="center">ML-powered manga translator, written in <b>Rust</b>.</p>

<p align="center">
<a href="https://github.com/koharu-rs/koharu/releases/latest" target="_blank"><img alt="GitHub Downloads (all assets, all releases)" src="https://img.shields.io/github/downloads/koharu-rs/koharu/total?style=for-the-badge&link=https%3A%2F%2Fgithub.com%2Fkoharu-rs%2Fkoharu%2Freleases%2Flatest"></a>
</p>

<p align="center">
<a href="https://trendshift.io/repositories/20649" target="_blank"><img src="https://trendshift.io/api/badge/repositories/20649" alt="koharu-rs%2Fkoharu | Trendshift" style="width: 250px; height: 55px;" width="250" height="55"/></a>
</p>

<p align="center">
<a href="https://koharu.rs/installation" target="_blank">Getting Started</a> · <a href="https://koharu.rs/" target="_blank">Docs</a> · <a href="https://github.com/koharu-rs/koharu/issues" target="_blank">Bug reports</a> · <a href="https://discord.gg/mHvHkxGnUY" target="_blank">Discord</a>
</p>

<p align="center">
<a href="https://koharu.rs/ja" target="_blank">日本語</a> | <a href="https://koharu.rs/zh" target="_blank">简体中文</a>
</p>

Koharu introduces a local-first workflow for manga translation, utilizing the power of ML to automate the process. It combines the capabilities of object detection, OCR, inpainting, and LLMs to create a seamless translation experience.

> [!NOTE]
> Koharu runs its vision models and LLMs **locally** on your machine to keep your data private and secure.

---

![screenshot](packages/docs/screenshot.png)

> [!NOTE]
> Join our [Discord server](https://discord.gg/mHvHkxGnUY) for support and discussion.

## Features

- [Projects](https://koharu.rs/guides/projects) from PNG, JPEG, WebP, AVIF, and JPEG XL images, archives, and PDFs, with long webtoon strips cut into pages and embedded ICC profiles, such as Adobe RGB, converted to sRGB
- [Gallery](https://koharu.rs/guides/gallery) for finding series on built-in manga sites and opening a chapter as a project
- [Selective pipeline](https://koharu.rs/guides/processing) for detection, OCR, translation, and inpainting at page or project scope
- [Detection, segmentation, and OCR](https://koharu.rs/models/vision) for panels, speech bubbles, text, and sound effects, reading Japanese, Chinese, Korean, and English manga text
- [Local GGUF inference and hosted providers](https://koharu.rs/models/providers) for LLM translation, including ChatGPT, GitHub Copilot, and Grok sign-in
- [Generative inpainting](https://koharu.rs/guides/cleanup) for source-text removal and artwork reconstruction
- [Proofreading](https://koharu.rs/guides/review) for correcting OCR and translation output
- [GPU-based canvas](https://koharu.rs/guides/canvas) with Photoshop-style tools, from Lasso and Magic Wand to Clone Stamp, and pen pressure, for cleanup, text placement, and page composition
- [Multilingual text shaping and layout](https://koharu.rs/guides/typesetting) with automatic fitting, font fallback, vertical CJK, ruby, and right-to-left text
- [PNG, JPEG, WebP, AVIF, JPEG XL, CBZ, PDF, and layered PSD export](https://koharu.rs/guides/export) for flattened delivery and layered editing
- [Reader](https://koharu.rs/guides/reader) for reading a project as a book, two pages at a time
- [Agent-driven workflow](https://koharu.rs/agent/projects) with an [MCP server](https://koharu.rs/agent/setup) for AI agents

## Hardware Acceleration

Koharu supports CUDA on Windows and Linux, ROCm / HIP on x86-64 Windows and Linux, Metal on Apple silicon, and Vulkan on Windows and Linux out of the box. See [Runtime and hardware requirements](https://koharu.rs/hardware) for model-specific guidance.

### CUDA

CUDA 13.3 requires an NVIDIA Turing-class or newer GPU and an R610 or newer driver. Check NVIDIA's official [CUDA toolkit, driver, and architecture matrix](https://docs.nvidia.com/datacenter/tesla/drivers/cuda-toolkit-driver-and-architecture-matrix.html) and install the [latest NVIDIA driver](https://www.nvidia.com/en-us/drivers/).

### ROCm / HIP

ROCm 10.1 support depends on the exact AMD GPU, operating system, and driver combination. Check AMD's official [ROCm 10.1.0 compatibility matrix](https://rocm.docs.amd.com/en/docs-10.1.0/compatibility/compatibility-matrix.html) and install a compatible [AMD driver](https://www.amd.com/en/support).

### Metal

Metal is available on Apple silicon Macs.

### Vulkan

Vulkan is available on Windows and Linux as an alternative to CUDA and ROCm / HIP. With Vulkan, some models still fall back to the CPU, which is slower.

## Machine Learning Models

Koharu uses separate models for detection, OCR, inpainting, and translation. [Vision and inpainting](https://koharu.rs/models/vision) and [translation](https://koharu.rs/models/translation) have separate model settings.

### Computer Vision Models

Detection, OCR, and inpainting models are selected separately.

#### Detection and Layout

The detection model finds panels, speech bubbles, text, and sound effects, with a mask over each text's glyphs.

- [Koharu Layout HighRes](https://huggingface.co/mayocream/koharu-layout-highres)

#### OCR

OCR reads source text from detected regions.

- [manga-ocr-ar-experimental](https://huggingface.co/muscgab/manga-ocr-ar-experimental)
- [Baberu OCR](https://huggingface.co/genshiai-daichi/baberu-ocr)
- [Hayai OCR](https://huggingface.co/JustANormalTinkerer/hayai-ocr-v2.7-supernova)
- [PaddleOCR-VL 1.8 manga](https://huggingface.co/mayocream/PaddleOCR-VL-1.8-manga-GGUF)

#### Inpainting

Inpainting reconstructs the image behind source text before the translation is rendered.

- [LaMa](https://huggingface.co/mayocream/lama-manga)
- [FLUX.3 Image Klein](https://huggingface.co/unsloth/flux-3-image-klein-GGUF)
- [Qwen-Image 2.1 Turbo](https://huggingface.co/unsloth/Qwen-Image-2.1-Turbo-GGUF)
- [Qwen-Image 2.1 Uncensored](https://huggingface.co/chatrlabs/Qwen-Image-2.1-Uncensored-Omni-Quantized)
- [Ideogram 4.6 dev](https://huggingface.co/leejet/Ideogram-4.6-dev-GGUF)

### Large Language Models

Translation can use a local language model or a remote API.

#### Translation Models

- [Index-Translate](https://huggingface.co/collections/IndexTeam/index-translate): 2B, 9B, 35B-A3B preview
- [Index-Nailong](https://huggingface.co/IndexTeam/Index-Nailong-9B-GGUF): 9B
- [Hy-MT3](https://huggingface.co/collections/tencent/hy-mt3): 1.8B, 7B, 30B-A3B
- [PLaMo 3 Translate](https://huggingface.co/collections/pfnet/plamo-3-translate): 0.8B, 2B, 8B, 31B
- [Qingqiu-MT](https://huggingface.co/WPS-Qingqiu/Qingqiu-MT-9B): 9B
- [Sakura](https://huggingface.co/SakuraLLM/Sakura-14B-Qwen3-v2.0beta1-GGUF): 14B v2.0 beta, Japanese to Simplified Chinese only, for non-commercial use

#### General-Purpose Local Models

- [LFM3](https://huggingface.co/collections/LiquidAI/lfm3): 1.7B
- [Gemma 4 QAT](https://huggingface.co/collections/unsloth/gemma-4-qat): E2B, E4B, 12B, 26B-A4B, 31B
- [Qwen 3.5](https://huggingface.co/collections/unsloth/qwen35): 0.8B, 2B, 4B, 9B, 27B, 35B-A3B
- [Qwen 3.6](https://huggingface.co/collections/unsloth/qwen36): 27B, 35B-A3B
- [Qwen 3.8](https://huggingface.co/collections/unsloth/qwen38): 27B
- [Qwen 4](https://huggingface.co/collections/unsloth/qwen4): 35B-A3B
- [Muse Glimmer 1.5](https://huggingface.co/unsloth/Muse-Glimmer-1.5-30B-GGUF): 30B
- [Inkling 2 Mini](https://huggingface.co/unsloth/Inkling-2-Mini-GGUF): 26B-A5B
- [Ternary Bonsai 2.5](https://huggingface.co/prism-ml/Ternary-Bonsai-2.5-27B-GGUF): 27B

#### Uncensored Local Models

[HauhauCS](https://huggingface.co/HauhauCS)'s uncensored Gemma 4 (E2B, E4B, 12B, 26B-A4B, 31B), Qwen 3.5 (2B, 4B, 9B), Qwen 3.6 (27B, 35B-A3B), Qwen 3.8 (27B), and Qwen 4 (35B-A3B), and [AtomicChat](https://huggingface.co/AtomicChat/Muse-Glimmer-1.5-30B-Uncensored-GGUF)'s uncensored Muse Glimmer 1.5 (30B).

#### Cloud Providers (BYOK)

Hosted LLM providers with an API key: [OpenAI](https://platform.openai.com/), [Anthropic](https://www.anthropic.com/api), [Google Gemini](https://ai.google.dev/), [xAI](https://docs.x.ai/developers), [DeepSeek](https://platform.deepseek.com/), [MiniMax](https://platform.minimax.io/), [Moonshot AI](https://platform.kimi.ai/), [Z.ai](https://docs.z.ai/), [Mistral AI](https://docs.mistral.ai/), [Xiaomi MiMo](https://platform.xiaomimimo.com/), [Cohere](https://docs.cohere.com/), [OpenRouter](https://openrouter.ai/), [OpenCode Zen](https://opencode.ai/zen), [OpenCode Go](https://opencode.ai/go), [Groq](https://console.groq.com/docs), [Together AI](https://docs.together.ai/), [Hugging Face](https://huggingface.co/docs/inference-providers), [Venice](https://docs.venice.ai/), and [Doubleword](https://docs.doubleword.ai/).

Subscriptions with sign-in: ChatGPT, [GitHub Copilot](https://github.com/features/copilot), and Grok with a SuperGrok or X Premium plan.

#### Self-Hosted Providers

Ollama and LM Studio, at their local addresses or a base URL you set, and one OpenAI-compatible endpoint at its base URL.

## Installation

Download release builds from the [releases page](https://github.com/koharu-rs/koharu/releases/latest). [Installation requirements and first launch](https://koharu.rs/installation) vary by operating system.

Builds are available for Windows (x64), macOS (Apple silicon), and Linux (x86-64 and ARM64).

### WinGet

Install on Windows with [winget](https://learn.microsoft.com/en-us/windows/package-manager/winget/):

```bash
winget install --id mayocream.koharu
```

### Homebrew

Install on macOS with [Homebrew](https://brew.sh/):

```bash
brew install --cask koharu
```

## Troubleshooting

Startup, runtime, model, and provider errors are covered in [Troubleshooting](https://koharu.rs/reference/troubleshooting). Koharu writes a log file of its INFO messages and above; its location is listed in [Formats and data](https://koharu.rs/reference/data#logs). Set `RUST_LOG` to `debug` or `trace` for verbose logs in a terminal:

```bash
# macOS / Linux
RUST_LOG=debug koharu
# Windows (PowerShell)
$env:RUST_LOG="debug"; koharu.exe
```

## Development

Platform dependencies and validation commands for local builds are listed in [Development Setup](https://koharu.rs/development/setup).

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) 1.97.1 or later (Rust 2024 edition)
- [Bun](https://bun.sh/) 1.3.14 or later
- [LLVM](https://llvm.org/) 22.1.8 or later
- [CMake](https://cmake.org/), and [Ninja](https://ninja-build.org/) on Windows
- [NASM](https://www.nasm.us/) on x86-64

### Install dependencies

```bash
bun install
```

### Development

```bash
bun dev
```

### Build

```bash
bun run build
```

The executable is written to `target/release`.

## Sponsorship

If Koharu is useful in your workflow, consider sponsoring the project.

- [GitHub Sponsors](https://github.com/sponsors/mayocream)
- [Patreon](https://www.patreon.com/mayocream)

![sponsors](./.github/sponsorkit/sponsors.svg)

## Contributors ❤️

Thanks to all the contributors who have helped make Koharu better!

<a href="https://github.com/koharu-rs/koharu/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=koharu-rs/koharu" />
</a>

## License

Copyright 2025-2026 Mayo Takanashi and Koharu contributors.

Koharu is dual-licensed under the [MIT License](LICENSE-MIT) or the
[Apache License, Version 2.0](LICENSE-APACHE), at your option.
