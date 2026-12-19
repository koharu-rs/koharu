//! The GGUF models Koharu offers, each pinned to a Hugging Face revision.
//! Ported from `koharu-translator`'s catalog.

use koharu_runtime::Repository;
use rig_core::catalog::ModelSpec;

use super::{
    Sampling,
    markup::{self, Markup},
};
use crate::{OCR, TRANSLATION};

pub(crate) struct Entry {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) repository: Repository,
    /// The first is the default.
    pub(crate) quantizations: &'static [Quantization],
    pub(crate) projector: Option<&'static str>,
    /// The tool-call and reasoning markup its chat template writes; a model
    /// without any reads its whole reply as its answer.
    pub(crate) markup: Option<&'static Markup>,
    /// A specialized kind, which its spec's `details.kind` holds, such as
    /// translation; `None` for a general model.
    pub(crate) kind: Option<&'static str>,
    pub(crate) sampling: Sampling,
    /// The languages it translates into, as BCP 47 tags; `None` for all.
    pub(crate) languages: Option<&'static [&'static str]>,
}

pub(crate) struct Quantization {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    /// The file llama.cpp opens: the whole model, or a split GGUF's first part.
    pub(crate) file: &'static str,
    /// A split GGUF's other parts, which llama.cpp reads from beside the
    /// first.
    pub(crate) parts: &'static [&'static str],
}

impl Quantization {
    const fn new(id: &'static str, name: &'static str, file: &'static str) -> Self {
        Self::split(id, name, file, &[])
    }

    const fn split(
        id: &'static str,
        name: &'static str,
        file: &'static str,
        parts: &'static [&'static str],
    ) -> Self {
        Self {
            id,
            name,
            file,
            parts,
        }
    }

    /// Every file it needs, the one llama.cpp opens first.
    pub(crate) fn files(&self) -> impl Iterator<Item = &'static str> {
        std::iter::once(self.file).chain(self.parts.iter().copied())
    }
}

/// The settings every entry shares: min-p 0.05 and no repeat penalty, which
/// would fall on the quote that opens each text of a JSON answer, and leave
/// texts blank.
const fn sampling(temperature: f64, top_k: u32, top_p: f64) -> Sampling {
    Sampling {
        temperature: Some(temperature),
        max_tokens: None,
        top_p: Some(top_p),
        seed: None,
        top_k: Some(top_k),
        min_p: Some(0.05),
        repeat_penalty: None,
        repeat_last_n: None,
        frequency_penalty: None,
        presence_penalty: None,
        enable_thinking: None,
        reasoning_effort: None,
    }
}

/// Greedy decoding with no penalties, as the translation models' cards
/// decode.
const GREEDY: Sampling = Sampling {
    temperature: Some(0.0),
    max_tokens: None,
    top_p: None,
    seed: None,
    top_k: None,
    min_p: None,
    repeat_penalty: None,
    repeat_last_n: None,
    frequency_penalty: None,
    presence_penalty: None,
    enable_thinking: None,
    reasoning_effort: None,
};

impl Entry {
    /// The model as rig describes it, but for the context it gets, which
    /// loading it says.
    pub(crate) fn spec(&self) -> ModelSpec {
        let mut spec = super::spec(self.id, self.markup, self.kind).with_display_name(self.name);
        spec.input.image = self.projector.is_some();
        spec
    }

    pub(crate) fn quantization(&self, id: Option<&str>) -> anyhow::Result<&'static Quantization> {
        let Some(id) = id else {
            return Ok(&self.quantizations[0]);
        };
        self.quantizations
            .iter()
            .find(|quantization| quantization.id == id)
            .ok_or_else(|| anyhow::anyhow!("{} has no {id} quantization", self.id))
    }
}

pub(crate) fn entry(id: &str) -> anyhow::Result<&'static Entry> {
    MODELS
        .iter()
        .find(|entry| entry.id == id)
        .ok_or_else(|| anyhow::anyhow!("the catalog has no {id}"))
}

pub(crate) static MODELS: &[Entry] = &[
    Entry {
        id: "lfm3-1.7b",
        name: "LFM3 1.7B",
        repository: Repository::model(
            "LiquidAI/LFM3-1.7B-GGUF",
            "cd0c74c575b5c416f3011b5b4c298077f26ca8c2",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "LFM3-1.7B-Q4_K_M.gguf"),
            Quantization::new("BF16", "BF16", "LFM3-1.7B-BF16.gguf"),
            Quantization::new("F16", "F16", "LFM3-1.7B-F16.gguf"),
            Quantization::new("NVFP4", "NVFP4", "LFM3-1.7B-NVFP4.gguf"),
            Quantization::new("QAD-Q4_0", "QAD Q4_0", "LFM3-1.7B-QAD-Q4_0.gguf"),
            Quantization::new("Q5_K_M", "Q5_K_M", "LFM3-1.7B-Q5_K_M.gguf"),
            Quantization::new("Q6_K", "Q6_K", "LFM3-1.7B-Q6_K.gguf"),
            Quantization::new("Q8_0", "Q8_0", "LFM3-1.7B-Q8_0.gguf"),
        ],
        projector: None,
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        // The model card's settings, which name no top-p.
        sampling: Sampling {
            top_p: None,
            repeat_penalty: Some(1.1),
            ..sampling(0.1, 50, 0.9)
        },
        languages: Some(&[
            "en-US", "ar-SA", "zh-CN", "fr-FR", "de-DE", "it-IT", "ja-JP", "ko-KR", "pt-PT",
            "es-ES", "vi-VN", "th-TH", "id-ID", "hi-IN", "ru-RU", "pl-PL",
        ]),
    },
    Entry {
        id: "gemma4-e2b-it",
        name: "Gemma 4 E2B Instruct",
        repository: Repository::model(
            "unsloth/gemma-4-E2B-it-qat-GGUF",
            "66a399f68ddd113b06dff02fca9523e55465d11d",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "gemma-4-E2B-it-qat-UD-Q4_K_XL.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "gemma-4-E2B-it-qat-UD-Q2_K_XL.gguf"),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::GEMMA4),
        kind: None,
        sampling: sampling(0.2, 64, 0.9),
        languages: None,
    },
    Entry {
        id: "gemma4-e4b-it",
        name: "Gemma 4 E4B Instruct",
        repository: Repository::model(
            "unsloth/gemma-4-E4B-it-qat-GGUF",
            "8c5a9e4fd5482e2be20fe0bf013b4c262a8f4265",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "gemma-4-E4B-it-qat-UD-Q4_K_XL.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "gemma-4-E4B-it-qat-UD-Q2_K_XL.gguf"),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::GEMMA4),
        kind: None,
        sampling: sampling(0.2, 64, 0.9),
        languages: None,
    },
    Entry {
        id: "gemma4-12b-it",
        name: "Gemma 4 12B Instruct",
        repository: Repository::model(
            "unsloth/gemma-4-12B-it-qat-GGUF",
            "980b060c40a8539ac159e0501a3e0f66a6365af3",
        ),
        quantizations: &[Quantization::new(
            "Q4_K_XL",
            "Q4_K XL",
            "gemma-4-12B-it-qat-UD-Q4_K_XL.gguf",
        )],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::GEMMA4),
        kind: None,
        sampling: sampling(0.2, 64, 0.9),
        languages: None,
    },
    Entry {
        id: "gemma4-26b-a4b-it",
        name: "Gemma 4 26B A4B Instruct",
        repository: Repository::model(
            "unsloth/gemma-4-26B-A4B-it-qat-GGUF",
            "7b92b5b28818151e8669af2e45e88d6086f490dd",
        ),
        quantizations: &[Quantization::new(
            "Q4_K_XL",
            "Q4_K XL",
            "gemma-4-26B-A4B-it-qat-UD-Q4_K_XL.gguf",
        )],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::GEMMA4),
        kind: None,
        sampling: sampling(0.2, 64, 0.9),
        languages: None,
    },
    Entry {
        id: "gemma4-31b-it",
        name: "Gemma 4 31B Instruct",
        repository: Repository::model(
            "unsloth/gemma-4-31B-it-qat-GGUF",
            "43cc1aeb31adf47ec06a854507ce552cd9862e6f",
        ),
        quantizations: &[Quantization::new(
            "Q4_K_XL",
            "Q4_K XL",
            "gemma-4-31B-it-qat-UD-Q4_K_XL.gguf",
        )],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::GEMMA4),
        kind: None,
        sampling: sampling(0.2, 64, 0.9),
        languages: None,
    },
    Entry {
        id: "gemma4-e2b-uncensored",
        name: "Gemma 4 E2B Uncensored",
        repository: Repository::model(
            "HauhauCS/Gemma-4-E2B-Uncensored-HauhauCS-Aggressive",
            "da8593c3e407afcd3e7da94ff2d69d77e2a28a48",
        ),
        quantizations: &[
            Quantization::new(
                "Q4_K_P",
                "Q4_K P",
                "Gemma-4-E2B-Uncensored-HauhauCS-Aggressive-Q4_K_P.gguf",
            ),
            Quantization::new(
                "IQ3_M",
                "IQ3 M",
                "Gemma-4-E2B-Uncensored-HauhauCS-Aggressive-IQ3_M.gguf",
            ),
            Quantization::new(
                "Q2_K_P",
                "Q2_K P",
                "Gemma-4-E2B-Uncensored-HauhauCS-Aggressive-Q2_K_P.gguf",
            ),
            Quantization::new(
                "Q3_K_P",
                "Q3_K P",
                "Gemma-4-E2B-Uncensored-HauhauCS-Aggressive-Q3_K_P.gguf",
            ),
            Quantization::new(
                "Q5_K_P",
                "Q5_K P",
                "Gemma-4-E2B-Uncensored-HauhauCS-Aggressive-Q5_K_P.gguf",
            ),
            Quantization::new(
                "Q6_K_P",
                "Q6_K P",
                "Gemma-4-E2B-Uncensored-HauhauCS-Aggressive-Q6_K_P.gguf",
            ),
            Quantization::new(
                "Q8_K_P",
                "Q8_K P",
                "Gemma-4-E2B-Uncensored-HauhauCS-Aggressive-Q8_K_P.gguf",
            ),
        ],
        projector: Some("mmproj-Gemma-4-E2B-Uncensored-HauhauCS-Aggressive-f16.gguf"),
        markup: Some(&markup::GEMMA4_NO_TOOLS),
        kind: None,
        sampling: sampling(0.2, 64, 0.9),
        languages: None,
    },
    Entry {
        id: "gemma4-e4b-uncensored",
        name: "Gemma 4 E4B Uncensored",
        repository: Repository::model(
            "HauhauCS/Gemma-4-E4B-Uncensored-HauhauCS-Aggressive",
            "45b6a334b4bcd1d7f37179df58b3b1d66a184e5d",
        ),
        quantizations: &[
            Quantization::new(
                "Q4_K_P",
                "Q4_K P",
                "Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-Q4_K_P.gguf",
            ),
            Quantization::new(
                "IQ3_M",
                "IQ3 M",
                "Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-IQ3_M.gguf",
            ),
            Quantization::new(
                "IQ4_XS",
                "IQ4 XS",
                "Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-IQ4_XS.gguf",
            ),
            Quantization::new(
                "Q2_K_P",
                "Q2_K P",
                "Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-Q2_K_P.gguf",
            ),
            Quantization::new(
                "Q3_K_P",
                "Q3_K P",
                "Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-Q3_K_P.gguf",
            ),
            Quantization::new(
                "Q5_K_P",
                "Q5_K P",
                "Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-Q5_K_P.gguf",
            ),
            Quantization::new(
                "Q6_K_P",
                "Q6_K P",
                "Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-Q6_K_P.gguf",
            ),
            Quantization::new(
                "Q8_K_P",
                "Q8_K P",
                "Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-Q8_K_P.gguf",
            ),
        ],
        projector: Some("mmproj-Gemma-4-E4B-Uncensored-HauhauCS-Aggressive-f16.gguf"),
        markup: Some(&markup::GEMMA4_NO_TOOLS),
        kind: None,
        sampling: sampling(0.2, 64, 0.9),
        languages: None,
    },
    Entry {
        id: "gemma4-12b-uncensored",
        name: "Gemma 4 12B Uncensored",
        repository: Repository::model(
            "HauhauCS/Gemma4-12B-QAT-Uncensored-HauhauCS-Balanced",
            "ae8045ac2bd216293ca49a3065da2c942dde4b68",
        ),
        quantizations: &[Quantization::new(
            "Q4_K_M",
            "Q4_K M",
            "Gemma4-12B-QAT-Uncensored-HauhauCS-Balanced-Q4_K_M.gguf",
        )],
        projector: Some("mmproj-Gemma4-12B-QAT-Uncensored-HauhauCS-Balanced-BF16.gguf"),
        markup: Some(&markup::GEMMA4),
        kind: None,
        sampling: sampling(0.2, 64, 0.9),
        languages: None,
    },
    Entry {
        id: "gemma4-26b-a4b-uncensored",
        name: "Gemma 4 26B A4B Uncensored",
        repository: Repository::model(
            "HauhauCS/Gemma4-26B-A4B-QAT-Uncensored-HauhauCS-Balanced-MTP",
            "f9093662a2e7ae0503f637088bc96f77a1a70c83",
        ),
        quantizations: &[Quantization::new(
            "Q4_K_M",
            "Q4_K M",
            "Gemma4-26B-A4B-QAT-Uncensored-HauhauCS-Balanced-Q4_K_M.gguf",
        )],
        projector: Some("mmproj-Gemma4-26B-A4B-QAT-Uncensored-HauhauCS-Balanced-BF16.gguf"),
        markup: Some(&markup::GEMMA4),
        kind: None,
        sampling: sampling(0.2, 64, 0.9),
        languages: None,
    },
    Entry {
        id: "gemma4-31b-uncensored",
        name: "Gemma 4 31B Uncensored",
        repository: Repository::model(
            "HauhauCS/Gemma4-31B-QAT-Uncensored-HauhauCS-Balanced-MTP",
            "9654466e82d83f5ebfe1518a369bc5900873abb1",
        ),
        quantizations: &[Quantization::new(
            "Q4_K_M",
            "Q4_K M",
            "Gemma4-31B-QAT-Uncensored-HauhauCS-Balanced-Q4_K_M.gguf",
        )],
        projector: Some("mmproj-Gemma4-31B-QAT-Uncensored-HauhauCS-Balanced-BF16.gguf"),
        markup: Some(&markup::GEMMA4),
        kind: None,
        sampling: sampling(0.2, 64, 0.9),
        languages: None,
    },
    Entry {
        id: "qwen3.5-0.8b",
        name: "Qwen 3.5 0.8B",
        repository: Repository::model(
            "unsloth/Qwen3.5-0.8B-GGUF",
            "6ab461498e2023f6e3c1baea90a8f0fe38ab64d0",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "Qwen3.5-0.8B-UD-Q4_K_XL.gguf"),
            Quantization::new("IQ2_M", "IQ2 M", "Qwen3.5-0.8B-UD-IQ2_M.gguf"),
            Quantization::new("IQ2_XXS", "IQ2 XXS", "Qwen3.5-0.8B-UD-IQ2_XXS.gguf"),
            Quantization::new("IQ3_XXS", "IQ3 XXS", "Qwen3.5-0.8B-UD-IQ3_XXS.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "Qwen3.5-0.8B-UD-Q2_K_XL.gguf"),
            Quantization::new("Q3_K_XL", "Q3_K XL", "Qwen3.5-0.8B-UD-Q3_K_XL.gguf"),
            Quantization::new("Q5_K_XL", "Q5_K XL", "Qwen3.5-0.8B-UD-Q5_K_XL.gguf"),
            Quantization::new("Q6_K_XL", "Q6_K XL", "Qwen3.5-0.8B-UD-Q6_K_XL.gguf"),
            Quantization::new("Q8_K_XL", "Q8_K XL", "Qwen3.5-0.8B-UD-Q8_K_XL.gguf"),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.9),
        languages: None,
    },
    Entry {
        id: "qwen3.5-2b",
        name: "Qwen 3.5 2B",
        repository: Repository::model(
            "unsloth/Qwen3.5-2B-GGUF",
            "f6d5376be1edb4d416d56da11e5397a961aca8ae",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "Qwen3.5-2B-UD-Q4_K_XL.gguf"),
            Quantization::new("IQ2_M", "IQ2 M", "Qwen3.5-2B-UD-IQ2_M.gguf"),
            Quantization::new("IQ2_XXS", "IQ2 XXS", "Qwen3.5-2B-UD-IQ2_XXS.gguf"),
            Quantization::new("IQ3_XXS", "IQ3 XXS", "Qwen3.5-2B-UD-IQ3_XXS.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "Qwen3.5-2B-UD-Q2_K_XL.gguf"),
            Quantization::new("Q3_K_XL", "Q3_K XL", "Qwen3.5-2B-UD-Q3_K_XL.gguf"),
            Quantization::new("Q5_K_XL", "Q5_K XL", "Qwen3.5-2B-UD-Q5_K_XL.gguf"),
            Quantization::new("Q6_K_XL", "Q6_K XL", "Qwen3.5-2B-UD-Q6_K_XL.gguf"),
            Quantization::new("Q8_K_XL", "Q8_K XL", "Qwen3.5-2B-UD-Q8_K_XL.gguf"),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.9),
        languages: None,
    },
    Entry {
        id: "qwen3.5-4b",
        name: "Qwen 3.5 4B",
        repository: Repository::model(
            "unsloth/Qwen3.5-4B-GGUF",
            "e87f176479d0855a907a41277aca2f8ee7a09523",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "Qwen3.5-4B-UD-Q4_K_XL.gguf"),
            Quantization::new("IQ2_M", "IQ2 M", "Qwen3.5-4B-UD-IQ2_M.gguf"),
            Quantization::new("IQ2_XXS", "IQ2 XXS", "Qwen3.5-4B-UD-IQ2_XXS.gguf"),
            Quantization::new("IQ3_XXS", "IQ3 XXS", "Qwen3.5-4B-UD-IQ3_XXS.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "Qwen3.5-4B-UD-Q2_K_XL.gguf"),
            Quantization::new("Q3_K_XL", "Q3_K XL", "Qwen3.5-4B-UD-Q3_K_XL.gguf"),
            Quantization::new("Q5_K_XL", "Q5_K XL", "Qwen3.5-4B-UD-Q5_K_XL.gguf"),
            Quantization::new("Q6_K_XL", "Q6_K XL", "Qwen3.5-4B-UD-Q6_K_XL.gguf"),
            Quantization::new("Q8_K_XL", "Q8_K XL", "Qwen3.5-4B-UD-Q8_K_XL.gguf"),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.9),
        languages: None,
    },
    Entry {
        id: "qwen3.5-9b",
        name: "Qwen 3.5 9B",
        repository: Repository::model(
            "unsloth/Qwen3.5-9B-GGUF",
            "3885219b6810b007914f3a7950a8d1b469d598a5",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "Qwen3.5-9B-UD-Q4_K_XL.gguf"),
            Quantization::new("IQ2_M", "IQ2 M", "Qwen3.5-9B-UD-IQ2_M.gguf"),
            Quantization::new("IQ2_XXS", "IQ2 XXS", "Qwen3.5-9B-UD-IQ2_XXS.gguf"),
            Quantization::new("IQ3_XXS", "IQ3 XXS", "Qwen3.5-9B-UD-IQ3_XXS.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "Qwen3.5-9B-UD-Q2_K_XL.gguf"),
            Quantization::new("Q3_K_XL", "Q3_K XL", "Qwen3.5-9B-UD-Q3_K_XL.gguf"),
            Quantization::new("Q5_K_XL", "Q5_K XL", "Qwen3.5-9B-UD-Q5_K_XL.gguf"),
            Quantization::new("Q6_K_XL", "Q6_K XL", "Qwen3.5-9B-UD-Q6_K_XL.gguf"),
            Quantization::new("Q8_K_XL", "Q8_K XL", "Qwen3.5-9B-UD-Q8_K_XL.gguf"),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.9),
        languages: None,
    },
    Entry {
        id: "qwen3.5-27b",
        name: "Qwen 3.5 27B",
        repository: Repository::model(
            "unsloth/Qwen3.5-27B-GGUF",
            "3221f178a6b842d04f1fb42f1c413534adcc0a6a",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "Qwen3.5-27B-UD-Q4_K_XL.gguf"),
            Quantization::new("IQ2_M", "IQ2 M", "Qwen3.5-27B-UD-IQ2_M.gguf"),
            Quantization::new("IQ2_XXS", "IQ2 XXS", "Qwen3.5-27B-UD-IQ2_XXS.gguf"),
            Quantization::new("IQ3_XXS", "IQ3 XXS", "Qwen3.5-27B-UD-IQ3_XXS.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "Qwen3.5-27B-UD-Q2_K_XL.gguf"),
            Quantization::new("Q3_K_XL", "Q3_K XL", "Qwen3.5-27B-UD-Q3_K_XL.gguf"),
            Quantization::new("Q5_K_XL", "Q5_K XL", "Qwen3.5-27B-UD-Q5_K_XL.gguf"),
            Quantization::new("Q6_K_XL", "Q6_K XL", "Qwen3.5-27B-UD-Q6_K_XL.gguf"),
            Quantization::new("Q8_K_XL", "Q8_K XL", "Qwen3.5-27B-UD-Q8_K_XL.gguf"),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.9),
        languages: None,
    },
    Entry {
        id: "qwen3.5-35b-a3b",
        name: "Qwen 3.5 35B A3B",
        repository: Repository::model(
            "unsloth/Qwen3.5-35B-A3B-GGUF",
            "bc014a17be43adabd7066b7a86075ff935c6a4e2",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "Qwen3.5-35B-A3B-UD-Q4_K_XL.gguf"),
            Quantization::new("IQ2_M", "IQ2 M", "Qwen3.5-35B-A3B-UD-IQ2_M.gguf"),
            Quantization::new("IQ2_XXS", "IQ2 XXS", "Qwen3.5-35B-A3B-UD-IQ2_XXS.gguf"),
            Quantization::new("IQ3_XXS", "IQ3 XXS", "Qwen3.5-35B-A3B-UD-IQ3_XXS.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "Qwen3.5-35B-A3B-UD-Q2_K_XL.gguf"),
            Quantization::new("Q3_K_XL", "Q3_K XL", "Qwen3.5-35B-A3B-UD-Q3_K_XL.gguf"),
            Quantization::new("Q5_K_XL", "Q5_K XL", "Qwen3.5-35B-A3B-UD-Q5_K_XL.gguf"),
            Quantization::new("Q6_K_XL", "Q6_K XL", "Qwen3.5-35B-A3B-UD-Q6_K_XL.gguf"),
            Quantization::new("Q8_K_XL", "Q8_K XL", "Qwen3.5-35B-A3B-UD-Q8_K_XL.gguf"),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.9),
        languages: None,
    },
    Entry {
        id: "qwen3.6-27b",
        name: "Qwen 3.6 27B",
        repository: Repository::model(
            "unsloth/Qwen3.6-27B-GGUF",
            "82d411acf4a06cfb8d9b073a5211bf410bfc29bf",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "Qwen3.6-27B-UD-Q4_K_XL.gguf"),
            Quantization::new("IQ2_M", "IQ2 M", "Qwen3.6-27B-UD-IQ2_M.gguf"),
            Quantization::new("IQ2_XXS", "IQ2 XXS", "Qwen3.6-27B-UD-IQ2_XXS.gguf"),
            Quantization::new("IQ3_XXS", "IQ3 XXS", "Qwen3.6-27B-UD-IQ3_XXS.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "Qwen3.6-27B-UD-Q2_K_XL.gguf"),
            Quantization::new("Q3_K_XL", "Q3_K XL", "Qwen3.6-27B-UD-Q3_K_XL.gguf"),
            Quantization::new("Q5_K_XL", "Q5_K XL", "Qwen3.6-27B-UD-Q5_K_XL.gguf"),
            Quantization::new("Q6_K_XL", "Q6_K XL", "Qwen3.6-27B-UD-Q6_K_XL.gguf"),
            Quantization::new("Q8_K_XL", "Q8_K XL", "Qwen3.6-27B-UD-Q8_K_XL.gguf"),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.8),
        languages: None,
    },
    Entry {
        id: "qwen3.6-35b-a3b",
        name: "Qwen 3.6 35B A3B",
        repository: Repository::model(
            "unsloth/Qwen3.6-35B-A3B-GGUF",
            "a483e9e6cbd595906af30beda3187c2663a1118c",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "Qwen3.6-35B-A3B-UD-Q4_K_XL.gguf"),
            Quantization::new("IQ1_M", "IQ1 M", "Qwen3.6-35B-A3B-UD-IQ1_M.gguf"),
            Quantization::new("IQ2_M", "IQ2 M", "Qwen3.6-35B-A3B-UD-IQ2_M.gguf"),
            Quantization::new("IQ2_XXS", "IQ2 XXS", "Qwen3.6-35B-A3B-UD-IQ2_XXS.gguf"),
            Quantization::new("IQ3_S", "IQ3 S", "Qwen3.6-35B-A3B-UD-IQ3_S.gguf"),
            Quantization::new("IQ3_XXS", "IQ3 XXS", "Qwen3.6-35B-A3B-UD-IQ3_XXS.gguf"),
            Quantization::new("IQ4_NL", "IQ4 NL", "Qwen3.6-35B-A3B-UD-IQ4_NL.gguf"),
            Quantization::new("IQ4_XS", "IQ4 XS", "Qwen3.6-35B-A3B-UD-IQ4_XS.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "Qwen3.6-35B-A3B-UD-Q2_K_XL.gguf"),
            Quantization::new("Q3_K_M", "Q3_K M", "Qwen3.6-35B-A3B-UD-Q3_K_M.gguf"),
            Quantization::new("Q3_K_S", "Q3_K S", "Qwen3.6-35B-A3B-UD-Q3_K_S.gguf"),
            Quantization::new("Q3_K_XL", "Q3_K XL", "Qwen3.6-35B-A3B-UD-Q3_K_XL.gguf"),
            Quantization::new("Q4_K_M", "Q4_K M", "Qwen3.6-35B-A3B-UD-Q4_K_M.gguf"),
            Quantization::new("Q4_K_S", "Q4_K S", "Qwen3.6-35B-A3B-UD-Q4_K_S.gguf"),
            Quantization::new("Q5_K_M", "Q5_K M", "Qwen3.6-35B-A3B-UD-Q5_K_M.gguf"),
            Quantization::new("Q5_K_S", "Q5_K S", "Qwen3.6-35B-A3B-UD-Q5_K_S.gguf"),
            Quantization::new("Q5_K_XL", "Q5_K XL", "Qwen3.6-35B-A3B-UD-Q5_K_XL.gguf"),
            Quantization::new("Q6_K", "Q6_K", "Qwen3.6-35B-A3B-UD-Q6_K.gguf"),
            Quantization::new("Q6_K_XL", "Q6_K XL", "Qwen3.6-35B-A3B-UD-Q6_K_XL.gguf"),
            Quantization::new("Q8_K_XL", "Q8_K XL", "Qwen3.6-35B-A3B-UD-Q8_K_XL.gguf"),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.8),
        languages: None,
    },
    Entry {
        id: "qwen3.8-27b",
        name: "Qwen 3.8 27B",
        repository: Repository::model(
            "unsloth/Qwen3.8-27B-GGUF",
            "4af51b3542f775b0a8e4b310bfb3f17e01c306c9",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "Qwen3.8-27B-UD-Q4_K_XL.gguf"),
            Quantization::new("IQ2_XXS", "IQ2 XXS", "Qwen3.8-27B-UD-IQ2_XXS.gguf"),
            Quantization::new("IQ3_XXS", "IQ3 XXS", "Qwen3.8-27B-UD-IQ3_XXS.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "Qwen3.8-27B-UD-Q2_K_XL.gguf"),
            Quantization::new("Q3_K_XL", "Q3_K XL", "Qwen3.8-27B-UD-Q3_K_XL.gguf"),
            Quantization::new("Q5_K_XL", "Q5_K XL", "Qwen3.8-27B-UD-Q5_K_XL.gguf"),
            Quantization::new("Q6_K_XL", "Q6_K XL", "Qwen3.8-27B-UD-Q6_K_XL.gguf"),
            Quantization::new("Q8_K_XL", "Q8_K XL", "Qwen3.8-27B-UD-Q8_K_XL.gguf"),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.8),
        languages: None,
    },
    Entry {
        id: "qwen4-35b-a3b",
        name: "Qwen 4 35B A3B",
        repository: Repository::model(
            "unsloth/Qwen4-35B-A3B-GGUF",
            "3260a77d6f04ad2a5b227b1915b6a1d148140fad",
        ),
        // Each quantization's second part holds only the n-gram embedding
        // table, which llama.cpp keeps in system memory.
        quantizations: &[
            Quantization::split(
                "Q4_K_XL",
                "Q4_K XL",
                "UD-Q4_K_XL/Qwen4-35B-A3B-UD-Q4_K_XL-00001-of-00002.gguf",
                &["UD-Q4_K_XL/Qwen4-35B-A3B-UD-Q4_K_XL-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "IQ1_M",
                "IQ1 M",
                "UD-IQ1_M/Qwen4-35B-A3B-UD-IQ1_M-00001-of-00002.gguf",
                &["UD-IQ1_M/Qwen4-35B-A3B-UD-IQ1_M-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "IQ1_S",
                "IQ1 S",
                "UD-IQ1_S/Qwen4-35B-A3B-UD-IQ1_S-00001-of-00002.gguf",
                &["UD-IQ1_S/Qwen4-35B-A3B-UD-IQ1_S-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "IQ2_M",
                "IQ2 M",
                "UD-IQ2_M/Qwen4-35B-A3B-UD-IQ2_M-00001-of-00002.gguf",
                &["UD-IQ2_M/Qwen4-35B-A3B-UD-IQ2_M-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "IQ2_S",
                "IQ2 S",
                "UD-IQ2_S/Qwen4-35B-A3B-UD-IQ2_S-00001-of-00002.gguf",
                &["UD-IQ2_S/Qwen4-35B-A3B-UD-IQ2_S-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "IQ2_XS",
                "IQ2 XS",
                "UD-IQ2_XS/Qwen4-35B-A3B-UD-IQ2_XS-00001-of-00002.gguf",
                &["UD-IQ2_XS/Qwen4-35B-A3B-UD-IQ2_XS-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "IQ2_XXS",
                "IQ2 XXS",
                "UD-IQ2_XXS/Qwen4-35B-A3B-UD-IQ2_XXS-00001-of-00002.gguf",
                &["UD-IQ2_XXS/Qwen4-35B-A3B-UD-IQ2_XXS-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "IQ3_S",
                "IQ3 S",
                "UD-IQ3_S/Qwen4-35B-A3B-UD-IQ3_S-00001-of-00002.gguf",
                &["UD-IQ3_S/Qwen4-35B-A3B-UD-IQ3_S-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "IQ3_XXS",
                "IQ3 XXS",
                "UD-IQ3_XXS/Qwen4-35B-A3B-UD-IQ3_XXS-00001-of-00002.gguf",
                &["UD-IQ3_XXS/Qwen4-35B-A3B-UD-IQ3_XXS-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "IQ4_NL",
                "IQ4 NL",
                "UD-IQ4_NL/Qwen4-35B-A3B-UD-IQ4_NL-00001-of-00002.gguf",
                &["UD-IQ4_NL/Qwen4-35B-A3B-UD-IQ4_NL-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "IQ4_XS",
                "IQ4 XS",
                "UD-IQ4_XS/Qwen4-35B-A3B-UD-IQ4_XS-00001-of-00002.gguf",
                &["UD-IQ4_XS/Qwen4-35B-A3B-UD-IQ4_XS-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "Q2_K_XL",
                "Q2_K XL",
                "UD-Q2_K_XL/Qwen4-35B-A3B-UD-Q2_K_XL-00001-of-00002.gguf",
                &["UD-Q2_K_XL/Qwen4-35B-A3B-UD-Q2_K_XL-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "Q3_K_XL",
                "Q3_K XL",
                "UD-Q3_K_XL/Qwen4-35B-A3B-UD-Q3_K_XL-00001-of-00002.gguf",
                &["UD-Q3_K_XL/Qwen4-35B-A3B-UD-Q3_K_XL-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "Q4_K_M",
                "Q4_K M",
                "UD-Q4_K_M/Qwen4-35B-A3B-UD-Q4_K_M-00001-of-00002.gguf",
                &["UD-Q4_K_M/Qwen4-35B-A3B-UD-Q4_K_M-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "Q4_K_S",
                "Q4_K S",
                "UD-Q4_K_S/Qwen4-35B-A3B-UD-Q4_K_S-00001-of-00002.gguf",
                &["UD-Q4_K_S/Qwen4-35B-A3B-UD-Q4_K_S-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "Q5_K_M",
                "Q5_K M",
                "UD-Q5_K_M/Qwen4-35B-A3B-UD-Q5_K_M-00001-of-00002.gguf",
                &["UD-Q5_K_M/Qwen4-35B-A3B-UD-Q5_K_M-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "Q5_K_S",
                "Q5_K S",
                "UD-Q5_K_S/Qwen4-35B-A3B-UD-Q5_K_S-00001-of-00002.gguf",
                &["UD-Q5_K_S/Qwen4-35B-A3B-UD-Q5_K_S-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "Q5_K_XL",
                "Q5_K XL",
                "UD-Q5_K_XL/Qwen4-35B-A3B-UD-Q5_K_XL-00001-of-00002.gguf",
                &["UD-Q5_K_XL/Qwen4-35B-A3B-UD-Q5_K_XL-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "Q6_K",
                "Q6_K",
                "UD-Q6_K/Qwen4-35B-A3B-UD-Q6_K-00001-of-00002.gguf",
                &["UD-Q6_K/Qwen4-35B-A3B-UD-Q6_K-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "Q6_K_XL",
                "Q6_K XL",
                "UD-Q6_K_XL/Qwen4-35B-A3B-UD-Q6_K_XL-00001-of-00002.gguf",
                &["UD-Q6_K_XL/Qwen4-35B-A3B-UD-Q6_K_XL-00002-of-00002.gguf"],
            ),
            Quantization::split(
                "Q8_K_XL",
                "Q8_K XL",
                "UD-Q8_K_XL/Qwen4-35B-A3B-UD-Q8_K_XL-00001-of-00002.gguf",
                &["UD-Q8_K_XL/Qwen4-35B-A3B-UD-Q8_K_XL-00002-of-00002.gguf"],
            ),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.8),
        languages: None,
    },
    Entry {
        id: "muse-glimmer-1.5-30b",
        name: "Muse Glimmer 1.5 30B",
        repository: Repository::model(
            "unsloth/Muse-Glimmer-1.5-30B-GGUF",
            "1491ead86f7115fd71108463163dbe4382e749d1",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "Muse-Glimmer-1.5-30B-UD-Q4_K_XL.gguf"),
            Quantization::new("IQ2_M", "IQ2 M", "Muse-Glimmer-1.5-30B-UD-IQ2_M.gguf"),
            Quantization::new("IQ2_XS", "IQ2 XS", "Muse-Glimmer-1.5-30B-UD-IQ2_XS.gguf"),
            Quantization::new("IQ2_XXS", "IQ2 XXS", "Muse-Glimmer-1.5-30B-UD-IQ2_XXS.gguf"),
            Quantization::new("IQ3_M", "IQ3 M", "Muse-Glimmer-1.5-30B-UD-IQ3_M.gguf"),
            Quantization::new("IQ3_XXS", "IQ3 XXS", "Muse-Glimmer-1.5-30B-UD-IQ3_XXS.gguf"),
            Quantization::new("IQ4_XS", "IQ4 XS", "Muse-Glimmer-1.5-30B-UD-IQ4_XS.gguf"),
            Quantization::new("NVFP4", "NVFP4", "Muse-Glimmer-1.5-30B-NVFP4.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "Muse-Glimmer-1.5-30B-UD-Q2_K_XL.gguf"),
            Quantization::new("Q3_K_XL", "Q3_K XL", "Muse-Glimmer-1.5-30B-UD-Q3_K_XL.gguf"),
            Quantization::new("Q5_K_L", "Q5_K L", "Muse-Glimmer-1.5-30B-UD-Q5_K_L.gguf"),
            Quantization::new("Q5_K_M", "Q5_K M", "Muse-Glimmer-1.5-30B-UD-Q5_K_M.gguf"),
            Quantization::new("Q5_K_XL", "Q5_K XL", "Muse-Glimmer-1.5-30B-UD-Q5_K_XL.gguf"),
            Quantization::new("Q6_K_XL", "Q6_K XL", "Muse-Glimmer-1.5-30B-UD-Q6_K_XL.gguf"),
            Quantization::new("Q8_0", "Q8_0", "Muse-Glimmer-1.5-30B-Q8_0.gguf"),
        ],
        projector: Some("mmproj-Muse-Glimmer-1.5-30B-BF16.gguf"),
        markup: Some(&markup::MUSE),
        kind: None,
        sampling: sampling(0.2, 64, 0.95),
        languages: None,
    },
    Entry {
        id: "ternary-bonsai-2.5-27b",
        name: "Ternary Bonsai 2.5 27B",
        repository: Repository::model(
            "prism-ml/Ternary-Bonsai-2.5-27B-GGUF",
            "28a7093cc25bc151cc2b284c5570f12ce343fdcf",
        ),
        // The repository's other files need its own llama.cpp.
        quantizations: &[
            Quantization::new(
                "Q2_0-MTP",
                "Q2_0 MTP",
                "Ternary-Bonsai-2.5-27B-Q2_0-mtp.gguf",
            ),
            Quantization::new("Q2_0", "Q2_0", "Ternary-Bonsai-2.5-27B-Q2_0.gguf"),
        ],
        projector: Some("Ternary-Bonsai-2.5-27B-mmproj-Q8_0.gguf"),
        markup: Some(&markup::BONSAI),
        kind: None,
        sampling: sampling(0.2, 20, 0.8),
        languages: None,
    },
    Entry {
        id: "inkling-2-mini",
        name: "Inkling 2 Mini",
        repository: Repository::model(
            "unsloth/Inkling-2-Mini-GGUF",
            "8078d149286eec7193795413b9e0643da6d11fa1",
        ),
        quantizations: &[
            Quantization::new("Q4_K_XL", "Q4_K XL", "Inkling-2-Mini-UD-Q4_K_XL.gguf"),
            Quantization::new("IQ1_M", "IQ1 M", "Inkling-2-Mini-UD-IQ1_M.gguf"),
            Quantization::new("IQ1_S", "IQ1 S", "Inkling-2-Mini-UD-IQ1_S.gguf"),
            Quantization::new("IQ2_XXS", "IQ2 XXS", "Inkling-2-Mini-UD-IQ2_XXS.gguf"),
            Quantization::new("IQ3_XXS", "IQ3 XXS", "Inkling-2-Mini-UD-IQ3_XXS.gguf"),
            Quantization::new("IQ4_XS", "IQ4 XS", "Inkling-2-Mini-UD-IQ4_XS.gguf"),
            Quantization::new("Q2_K_XL", "Q2_K XL", "Inkling-2-Mini-UD-Q2_K_XL.gguf"),
            Quantization::new("Q3_K_XL", "Q3_K XL", "Inkling-2-Mini-UD-Q3_K_XL.gguf"),
            Quantization::new("Q4_K_M", "Q4_K M", "Inkling-2-Mini-UD-Q4_K_M.gguf"),
            Quantization::new("Q8_K_XL", "Q8_K XL", "Inkling-2-Mini-UD-Q8_K_XL.gguf"),
        ],
        projector: Some("mmproj-F16.gguf"),
        markup: Some(&markup::INKLING),
        kind: None,
        // Its GGUF names no top-k and no top-p.
        sampling: Sampling {
            temperature: Some(0.2),
            min_p: Some(0.05),
            ..GREEDY
        },
        languages: None,
    },
    Entry {
        id: "qwen3.5-2b-uncensored",
        name: "Qwen 3.5 2B Uncensored",
        repository: Repository::model(
            "HauhauCS/Qwen3.5-2B-Uncensored-HauhauCS-Aggressive",
            "2bcf35c1ebf62c837c12c1aa90b578ff4717e831",
        ),
        quantizations: &[
            Quantization::new(
                "Q4_K_M",
                "Q4_K M",
                "Qwen3.5-2B-Uncensored-HauhauCS-Aggressive-Q4_K_M.gguf",
            ),
            Quantization::new(
                "BF16",
                "BF16",
                "Qwen3.5-2B-Uncensored-HauhauCS-Aggressive-BF16.gguf",
            ),
            Quantization::new(
                "Q6_K",
                "Q6_K",
                "Qwen3.5-2B-Uncensored-HauhauCS-Aggressive-Q6_K.gguf",
            ),
            Quantization::new(
                "Q8_0",
                "Q8_0",
                "Qwen3.5-2B-Uncensored-HauhauCS-Aggressive-Q8_0.gguf",
            ),
        ],
        projector: Some("mmproj-Qwen3.5-2B-Uncensored-HauhauCS-Aggressive-f16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.9),
        languages: None,
    },
    Entry {
        id: "qwen3.5-4b-uncensored",
        name: "Qwen 3.5 4B Uncensored",
        repository: Repository::model(
            "HauhauCS/Qwen3.5-4B-Uncensored-HauhauCS-Aggressive",
            "c09cdbcdb1fefad6d335809d445621b5f5ba0c6e",
        ),
        quantizations: &[
            Quantization::new(
                "Q4_K_M",
                "Q4_K M",
                "Qwen3.5-4B-Uncensored-HauhauCS-Aggressive-Q4_K_M.gguf",
            ),
            Quantization::new(
                "BF16",
                "BF16",
                "Qwen3.5-4B-Uncensored-HauhauCS-Aggressive-BF16.gguf",
            ),
            Quantization::new(
                "Q6_K",
                "Q6_K",
                "Qwen3.5-4B-Uncensored-HauhauCS-Aggressive-Q6_K.gguf",
            ),
            Quantization::new(
                "Q8_0",
                "Q8_0",
                "Qwen3.5-4B-Uncensored-HauhauCS-Aggressive-Q8_0.gguf",
            ),
        ],
        projector: Some("mmproj-Qwen3.5-4B-Uncensored-HauhauCS-Aggressive-BF16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.9),
        languages: None,
    },
    Entry {
        id: "qwen3.5-9b-uncensored",
        name: "Qwen 3.5 9B Uncensored",
        repository: Repository::model(
            "HauhauCS/Qwen3.5-9B-Uncensored-HauhauCS-Aggressive",
            "0a41c68809d375475f954be12ba7c40efa56c2a9",
        ),
        quantizations: &[
            Quantization::new(
                "Q4_K_M",
                "Q4_K M",
                "Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-Q4_K_M.gguf",
            ),
            Quantization::new(
                "BF16",
                "BF16",
                "Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-BF16.gguf",
            ),
            Quantization::new(
                "Q6_K",
                "Q6_K",
                "Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-Q6_K.gguf",
            ),
            Quantization::new(
                "Q8_0",
                "Q8_0",
                "Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-Q8_0.gguf",
            ),
        ],
        projector: Some("mmproj-Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-BF16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.9),
        languages: None,
    },
    Entry {
        id: "qwen3.6-27b-uncensored",
        name: "Qwen 3.6 27B Uncensored",
        repository: Repository::model(
            "HauhauCS/Qwen3.6-27B-Uncensored-HauhauCS-Balanced",
            "9a28c2fbd15f21fb8ed204074c6f58d5bc889941",
        ),
        quantizations: &[
            Quantization::new(
                "Q4_K_P",
                "Q4_K P",
                "Qwen3.6-27B-Uncensored-HauhauCS-Balanced-Q4_K_P.gguf",
            ),
            Quantization::new(
                "IQ2_M",
                "IQ2 M",
                "Qwen3.6-27B-Uncensored-HauhauCS-Balanced-IQ2_M.gguf",
            ),
            Quantization::new(
                "IQ3_M",
                "IQ3 M",
                "Qwen3.6-27B-Uncensored-HauhauCS-Balanced-IQ3_M.gguf",
            ),
            Quantization::new(
                "IQ3_XS",
                "IQ3 XS",
                "Qwen3.6-27B-Uncensored-HauhauCS-Balanced-IQ3_XS.gguf",
            ),
            Quantization::new(
                "IQ4_XS",
                "IQ4 XS",
                "Qwen3.6-27B-Uncensored-HauhauCS-Balanced-IQ4_XS.gguf",
            ),
            Quantization::new(
                "Q2_K_P",
                "Q2_K P",
                "Qwen3.6-27B-Uncensored-HauhauCS-Balanced-Q2_K_P.gguf",
            ),
            Quantization::new(
                "Q3_K_P",
                "Q3_K P",
                "Qwen3.6-27B-Uncensored-HauhauCS-Balanced-Q3_K_P.gguf",
            ),
            Quantization::new(
                "Q5_K_P",
                "Q5_K P",
                "Qwen3.6-27B-Uncensored-HauhauCS-Balanced-Q5_K_P.gguf",
            ),
            Quantization::new(
                "Q6_K_P",
                "Q6_K P",
                "Qwen3.6-27B-Uncensored-HauhauCS-Balanced-Q6_K_P.gguf",
            ),
            Quantization::new(
                "Q8_K_P",
                "Q8_K P",
                "Qwen3.6-27B-Uncensored-HauhauCS-Balanced-Q8_K_P.gguf",
            ),
        ],
        projector: Some("mmproj-Qwen3.6-27B-Uncensored-HauhauCS-Balanced-f16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.8),
        languages: None,
    },
    Entry {
        id: "qwen3.6-35b-a3b-uncensored",
        name: "Qwen 3.6 35B A3B Uncensored",
        repository: Repository::model(
            "HauhauCS/Qwen3.6-35B-A3B-Uncensored-HauhauCS-Aggressive",
            "f12a584fecbeb5f20001130d8ecd66c9327ae685",
        ),
        quantizations: &[
            Quantization::new(
                "Q4_K_P",
                "Q4_K P",
                "Qwen3.6-35B-A3B-Uncensored-HauhauCS-Aggressive-Q4_K_P.gguf",
            ),
            Quantization::new(
                "IQ2_M",
                "IQ2 M",
                "Qwen3.6-35B-A3B-Uncensored-HauhauCS-Aggressive-IQ2_M.gguf",
            ),
            Quantization::new(
                "IQ3_M",
                "IQ3 M",
                "Qwen3.6-35B-A3B-Uncensored-HauhauCS-Aggressive-IQ3_M.gguf",
            ),
            Quantization::new(
                "IQ4_XS",
                "IQ4 XS",
                "Qwen3.6-35B-A3B-Uncensored-HauhauCS-Aggressive-IQ4_XS.gguf",
            ),
            Quantization::new(
                "Q2_K_P",
                "Q2_K P",
                "Qwen3.6-35B-A3B-Uncensored-HauhauCS-Aggressive-Q2_K_P.gguf",
            ),
            Quantization::new(
                "Q3_K_P",
                "Q3_K P",
                "Qwen3.6-35B-A3B-Uncensored-HauhauCS-Aggressive-Q3_K_P.gguf",
            ),
            Quantization::new(
                "Q5_K_P",
                "Q5_K P",
                "Qwen3.6-35B-A3B-Uncensored-HauhauCS-Aggressive-Q5_K_P.gguf",
            ),
            Quantization::new(
                "Q6_K_P",
                "Q6_K P",
                "Qwen3.6-35B-A3B-Uncensored-HauhauCS-Aggressive-Q6_K_P.gguf",
            ),
            Quantization::new(
                "Q8_K_P",
                "Q8_K P",
                "Qwen3.6-35B-A3B-Uncensored-HauhauCS-Aggressive-Q8_K_P.gguf",
            ),
        ],
        projector: Some("mmproj-Qwen3.6-35B-A3B-Uncensored-HauhauCS-Aggressive-f16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.8),
        languages: None,
    },
    Entry {
        id: "qwen3.8-27b-uncensored",
        name: "Qwen 3.8 27B Uncensored",
        repository: Repository::model(
            "HauhauCS/Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-MTP-GGUF",
            "993a5971fda8f30dd1b7eb2654792ba4415c7460",
        ),
        quantizations: &[
            Quantization::new(
                "Q4_K_P",
                "Q4_K P",
                "Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-Q4_K_P.gguf",
            ),
            Quantization::new(
                "IQ2_M",
                "IQ2 M",
                "Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-IQ2_M.gguf",
            ),
            Quantization::new(
                "IQ3_M",
                "IQ3 M",
                "Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-IQ3_M.gguf",
            ),
            Quantization::new(
                "IQ3_XS",
                "IQ3 XS",
                "Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-IQ3_XS.gguf",
            ),
            Quantization::new(
                "IQ4_XS",
                "IQ4 XS",
                "Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-IQ4_XS.gguf",
            ),
            Quantization::new(
                "Q2_K_P",
                "Q2_K P",
                "Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-Q2_K_P.gguf",
            ),
            Quantization::new(
                "Q3_K_P",
                "Q3_K P",
                "Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-Q3_K_P.gguf",
            ),
            Quantization::new(
                "Q5_K_P",
                "Q5_K P",
                "Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-Q5_K_P.gguf",
            ),
            Quantization::new(
                "Q6_K_P",
                "Q6_K P",
                "Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-Q6_K_P.gguf",
            ),
            Quantization::new(
                "Q8_K_P",
                "Q8_K P",
                "Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-Q8_K_P.gguf",
            ),
        ],
        projector: Some("mmproj-Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-BF16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.8),
        languages: None,
    },
    Entry {
        id: "qwen4-35b-a3b-uncensored",
        name: "Qwen 4 35B A3B Uncensored",
        repository: Repository::model(
            "HauhauCS/Qwen4-35B-A3B-Uncensored-HauhauCS-Balanced",
            "0750406588815b19857082c9c05c7ba4ba05ce21",
        ),
        quantizations: &[
            Quantization::new(
                "Q4_K_P",
                "Q4_K P",
                "Qwen4-35B-A3B-Uncensored-HauhauCS-Balanced-Q4_K_P.gguf",
            ),
            Quantization::new(
                "IQ2_M",
                "IQ2 M",
                "Qwen4-35B-A3B-Uncensored-HauhauCS-Balanced-IQ2_M.gguf",
            ),
            Quantization::new(
                "IQ3_M",
                "IQ3 M",
                "Qwen4-35B-A3B-Uncensored-HauhauCS-Balanced-IQ3_M.gguf",
            ),
            Quantization::new(
                "IQ3_XS",
                "IQ3 XS",
                "Qwen4-35B-A3B-Uncensored-HauhauCS-Balanced-IQ3_XS.gguf",
            ),
            Quantization::new(
                "IQ4_XS",
                "IQ4 XS",
                "Qwen4-35B-A3B-Uncensored-HauhauCS-Balanced-IQ4_XS.gguf",
            ),
            Quantization::new(
                "Q2_K_P",
                "Q2_K P",
                "Qwen4-35B-A3B-Uncensored-HauhauCS-Balanced-Q2_K_P.gguf",
            ),
            Quantization::new(
                "Q3_K_P",
                "Q3_K P",
                "Qwen4-35B-A3B-Uncensored-HauhauCS-Balanced-Q3_K_P.gguf",
            ),
            Quantization::new(
                "Q5_K_P",
                "Q5_K P",
                "Qwen4-35B-A3B-Uncensored-HauhauCS-Balanced-Q5_K_P.gguf",
            ),
            Quantization::new(
                "Q6_K_P",
                "Q6_K P",
                "Qwen4-35B-A3B-Uncensored-HauhauCS-Balanced-Q6_K_P.gguf",
            ),
            Quantization::new(
                "Q8_K_P",
                "Q8_K P",
                "Qwen4-35B-A3B-Uncensored-HauhauCS-Balanced-Q8_K_P.gguf",
            ),
        ],
        projector: Some("mmproj-Qwen4-35B-A3B-Uncensored-HauhauCS-Balanced-f16.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: None,
        sampling: sampling(0.2, 20, 0.8),
        languages: None,
    },
    Entry {
        id: "muse-glimmer-1.5-30b-uncensored",
        name: "Muse Glimmer 1.5 30B Uncensored",
        repository: Repository::model(
            "AtomicChat/Muse-Glimmer-1.5-30B-Uncensored-GGUF",
            "be02fed9b4b2145d47068a2589e4cfcfef374b56",
        ),
        quantizations: &[
            Quantization::new(
                "Q4_K_M",
                "Q4_K M",
                "Muse-Glimmer-1.5-30B-Uncensored-Q4_K_M.gguf",
            ),
            Quantization::new(
                "IQ2_M",
                "IQ2 M",
                "Muse-Glimmer-1.5-30B-Uncensored-IQ2_M.gguf",
            ),
            Quantization::new(
                "IQ2_S",
                "IQ2 S",
                "Muse-Glimmer-1.5-30B-Uncensored-IQ2_S.gguf",
            ),
            Quantization::new(
                "IQ2_XS",
                "IQ2 XS",
                "Muse-Glimmer-1.5-30B-Uncensored-IQ2_XS.gguf",
            ),
            Quantization::new(
                "IQ2_XXS",
                "IQ2 XXS",
                "Muse-Glimmer-1.5-30B-Uncensored-IQ2_XXS.gguf",
            ),
            Quantization::new(
                "IQ3_S",
                "IQ3 S",
                "Muse-Glimmer-1.5-30B-Uncensored-IQ3_S.gguf",
            ),
            Quantization::new(
                "IQ3_XXS",
                "IQ3 XXS",
                "Muse-Glimmer-1.5-30B-Uncensored-IQ3_XXS.gguf",
            ),
            Quantization::new(
                "IQ4_XS",
                "IQ4 XS",
                "Muse-Glimmer-1.5-30B-Uncensored-IQ4_XS.gguf",
            ),
            Quantization::new("Q2_K", "Q2_K", "Muse-Glimmer-1.5-30B-Uncensored-Q2_K.gguf"),
            Quantization::new(
                "Q3_K_M",
                "Q3_K M",
                "Muse-Glimmer-1.5-30B-Uncensored-Q3_K_M.gguf",
            ),
            Quantization::new(
                "Q5_K_M",
                "Q5_K M",
                "Muse-Glimmer-1.5-30B-Uncensored-Q5_K_M.gguf",
            ),
            Quantization::new("Q6_K", "Q6_K", "Muse-Glimmer-1.5-30B-Uncensored-Q6_K.gguf"),
            Quantization::new("Q8_0", "Q8_0", "Muse-Glimmer-1.5-30B-Uncensored-Q8_0.gguf"),
        ],
        projector: Some("mmproj-Muse-Glimmer-1.5-30B-Uncensored-F16.gguf"),
        markup: Some(&markup::MUSE),
        kind: None,
        sampling: sampling(0.2, 64, 0.95),
        languages: None,
    },
    Entry {
        id: "index-translate-2b",
        name: "Index-Translate 2B",
        repository: Repository::model(
            "IndexTeam/Index-Translate-2B-GGUF",
            "3a0eca6ce931d88d00614d427ab3ed8ff0743902",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "Index-Translate-2B.Q4_K_M.gguf"),
            Quantization::new("Q2_K", "Q2_K", "Index-Translate-2B.Q2_K.gguf"),
            Quantization::new("Q3_K_S", "Q3_K_S", "Index-Translate-2B.Q3_K_S.gguf"),
            Quantization::new("Q3_K_M", "Q3_K_M", "Index-Translate-2B.Q3_K_M.gguf"),
            Quantization::new("Q3_K_L", "Q3_K_L", "Index-Translate-2B.Q3_K_L.gguf"),
            Quantization::new("IQ4_XS", "IQ4_XS", "Index-Translate-2B.IQ4_XS.gguf"),
            Quantization::new("Q4_K_S", "Q4_K_S", "Index-Translate-2B.Q4_K_S.gguf"),
            Quantization::new("Q5_K_S", "Q5_K_S", "Index-Translate-2B.Q5_K_S.gguf"),
            Quantization::new("Q5_K_M", "Q5_K_M", "Index-Translate-2B.Q5_K_M.gguf"),
            Quantization::new("Q6_K", "Q6_K", "Index-Translate-2B.Q6_K.gguf"),
            Quantization::new("Q8_0", "Q8_0", "Index-Translate-2B.Q8_0.gguf"),
            Quantization::new("F16", "F16", "Index-Translate-2B.f16.gguf"),
        ],
        // The Q8_0 projector, which the card recommends for local use.
        projector: Some("Index-Translate-2B.mmproj-Q8_0.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: Some(TRANSLATION),
        sampling: GREEDY,
        languages: None,
    },
    Entry {
        id: "index-translate-9b",
        name: "Index-Translate 9B",
        repository: Repository::model(
            "IndexTeam/Index-Translate-9B-GGUF",
            "645939fbab839a656f1bc39975a872bc8ad749f8",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "Index-Translate-9B.Q4_K_M.gguf"),
            Quantization::new("Q2_K", "Q2_K", "Index-Translate-9B.Q2_K.gguf"),
            Quantization::new("Q3_K_S", "Q3_K_S", "Index-Translate-9B.Q3_K_S.gguf"),
            Quantization::new("Q3_K_M", "Q3_K_M", "Index-Translate-9B.Q3_K_M.gguf"),
            Quantization::new("Q3_K_L", "Q3_K_L", "Index-Translate-9B.Q3_K_L.gguf"),
            Quantization::new("IQ4_XS", "IQ4_XS", "Index-Translate-9B.IQ4_XS.gguf"),
            Quantization::new("Q4_K_S", "Q4_K_S", "Index-Translate-9B.Q4_K_S.gguf"),
            Quantization::new("Q5_K_S", "Q5_K_S", "Index-Translate-9B.Q5_K_S.gguf"),
            Quantization::new("Q5_K_M", "Q5_K_M", "Index-Translate-9B.Q5_K_M.gguf"),
            Quantization::new("Q6_K", "Q6_K", "Index-Translate-9B.Q6_K.gguf"),
            Quantization::new("Q8_0", "Q8_0", "Index-Translate-9B.Q8_0.gguf"),
            Quantization::new("F16", "F16", "Index-Translate-9B.f16.gguf"),
        ],
        // The Q8_0 projector, which the card recommends for local use.
        projector: Some("Index-Translate-9B.mmproj-Q8_0.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: Some(TRANSLATION),
        sampling: GREEDY,
        languages: None,
    },
    Entry {
        id: "index-translate-35b-a3b-preview",
        name: "Index-Translate 35B A3B Preview",
        repository: Repository::model(
            "IndexTeam/Index-Translate-35B-A3B-preview-GGUF",
            "3319ce338363a181c6c20c06b7379063d9baf484",
        ),
        quantizations: &[
            Quantization::new(
                "Q4_K_M",
                "Q4_K_M",
                "Index-Translate-35B-A3B-preview.Q4_K_M.gguf",
            ),
            Quantization::new("Q2_K", "Q2_K", "Index-Translate-35B-A3B-preview.Q2_K.gguf"),
            Quantization::new(
                "Q3_K_S",
                "Q3_K_S",
                "Index-Translate-35B-A3B-preview.Q3_K_S.gguf",
            ),
            Quantization::new(
                "Q3_K_M",
                "Q3_K_M",
                "Index-Translate-35B-A3B-preview.Q3_K_M.gguf",
            ),
            Quantization::new(
                "Q3_K_L",
                "Q3_K_L",
                "Index-Translate-35B-A3B-preview.Q3_K_L.gguf",
            ),
            Quantization::new(
                "IQ4_XS",
                "IQ4_XS",
                "Index-Translate-35B-A3B-preview.IQ4_XS.gguf",
            ),
            Quantization::new(
                "Q4_K_S",
                "Q4_K_S",
                "Index-Translate-35B-A3B-preview.Q4_K_S.gguf",
            ),
            Quantization::new(
                "Q5_K_S",
                "Q5_K_S",
                "Index-Translate-35B-A3B-preview.Q5_K_S.gguf",
            ),
            Quantization::new(
                "Q5_K_M",
                "Q5_K_M",
                "Index-Translate-35B-A3B-preview.Q5_K_M.gguf",
            ),
            Quantization::new("Q6_K", "Q6_K", "Index-Translate-35B-A3B-preview.Q6_K.gguf"),
            Quantization::new("Q8_0", "Q8_0", "Index-Translate-35B-A3B-preview.Q8_0.gguf"),
        ],
        // The Q8_0 projector, which the card recommends for local use.
        projector: Some("Index-Translate-35B-A3B-preview.mmproj-Q8_0.gguf"),
        markup: Some(&markup::FUNCTION_TAGS),
        kind: Some(TRANSLATION),
        sampling: GREEDY,
        languages: None,
    },
    // Index-Translate 9B merged with the family's long-document model.
    Entry {
        id: "index-nailong-9b",
        name: "Index-Nailong 9B",
        repository: Repository::model(
            "IndexTeam/Index-Nailong-9B-GGUF",
            "6a495efa273b70f41ac94ce649b1bdb2465dc520",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "Index-Nailong-9B.Q4_K_M.gguf"),
            Quantization::new("Q2_K", "Q2_K", "Index-Nailong-9B.Q2_K.gguf"),
            Quantization::new("Q3_K_S", "Q3_K_S", "Index-Nailong-9B.Q3_K_S.gguf"),
            Quantization::new("Q3_K_M", "Q3_K_M", "Index-Nailong-9B.Q3_K_M.gguf"),
            Quantization::new("Q3_K_L", "Q3_K_L", "Index-Nailong-9B.Q3_K_L.gguf"),
            Quantization::new("IQ4_XS", "IQ4_XS", "Index-Nailong-9B.IQ4_XS.gguf"),
            Quantization::new("Q4_K_S", "Q4_K_S", "Index-Nailong-9B.Q4_K_S.gguf"),
            Quantization::new("Q5_K_S", "Q5_K_S", "Index-Nailong-9B.Q5_K_S.gguf"),
            Quantization::new("Q5_K_M", "Q5_K_M", "Index-Nailong-9B.Q5_K_M.gguf"),
            Quantization::new("Q6_K", "Q6_K", "Index-Nailong-9B.Q6_K.gguf"),
            Quantization::new("Q8_0", "Q8_0", "Index-Nailong-9B.Q8_0.gguf"),
            Quantization::new("F16", "F16", "Index-Nailong-9B.f16.gguf"),
        ],
        projector: None,
        markup: Some(&markup::FUNCTION_TAGS),
        kind: Some(TRANSLATION),
        sampling: GREEDY,
        languages: None,
    },
    Entry {
        id: "hy-mt3-1.8b",
        name: "Hy-MT3 1.8B",
        repository: Repository::model(
            "tencent/Hy-MT3-1.8B-GGUF",
            "02969629feae5b30a9c084179517a5de188f8862",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "Hy-MT3-1.8B-Q4_K_M.gguf"),
            Quantization::new("Q8_0", "Q8_0", "Hy-MT3-1.8B-Q8_0.gguf"),
        ],
        projector: None,
        markup: None,
        kind: Some(TRANSLATION),
        // The card's settings for its 1.8B and 7B.
        sampling: Sampling {
            temperature: Some(0.7),
            top_p: Some(0.6),
            top_k: Some(20),
            repeat_penalty: Some(1.05),
            ..GREEDY
        },
        languages: None,
    },
    Entry {
        id: "hy-mt3-7b",
        name: "Hy-MT3 7B",
        repository: Repository::model(
            "tencent/Hy-MT3-7B-GGUF",
            "4447cb3fa166b0a9b7219fe942a7fa979ac46423",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "Hy-MT3-7B-Q4_K_M.gguf"),
            Quantization::new("IQ2", "IQ2", "Hy-MT3-7B-IQ2.gguf"),
            Quantization::new("Q8_0", "Q8_0", "Hy-MT3-7B-Q8_0.gguf"),
        ],
        projector: None,
        markup: None,
        kind: Some(TRANSLATION),
        // The card's settings for its 1.8B and 7B.
        sampling: Sampling {
            temperature: Some(0.7),
            top_p: Some(0.6),
            top_k: Some(20),
            repeat_penalty: Some(1.05),
            ..GREEDY
        },
        languages: None,
    },
    Entry {
        id: "hy-mt3-30b-a3b",
        name: "Hy-MT3 30B A3B",
        repository: Repository::model(
            "tencent/Hy-MT3-30B-A3B-GGUF",
            "f42e8581c94e4d1b2259d6171fa199a7fae56edd",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "Hy-MT3-30B-A3B-Q4_K_M.gguf"),
            Quantization::new("IQ2", "IQ2", "Hy-MT3-30B-A3B-IQ2.gguf"),
            Quantization::new("Q8_0", "Q8_0", "Hy-MT3-30B-A3B-Q8_0.gguf"),
        ],
        projector: None,
        markup: None,
        kind: Some(TRANSLATION),
        // The card's settings for this size, which sample the whole
        // distribution.
        sampling: Sampling {
            temperature: Some(0.7),
            ..GREEDY
        },
        languages: None,
    },
    Entry {
        id: "plamo-3-translate-0.8b",
        name: "PLaMo 3 Translate 0.8B",
        repository: Repository::model(
            "pfnet/plamo-3-translate-0.8b-GGUF",
            "7de4409f84a9d70e3a5e87b81e84883d49f77b58",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "plamo-3-translate-0.8b-Q4_K_M.gguf"),
            Quantization::new("Q2_K", "Q2_K", "plamo-3-translate-0.8b-Q2_K.gguf"),
            Quantization::new("Q3_K_M", "Q3_K_M", "plamo-3-translate-0.8b-Q3_K_M.gguf"),
            Quantization::new("Q4_0", "Q4_0", "plamo-3-translate-0.8b-Q4_0.gguf"),
        ],
        projector: None,
        markup: None,
        kind: Some(TRANSLATION),
        sampling: GREEDY,
        languages: None,
    },
    Entry {
        id: "plamo-3-translate-2b",
        name: "PLaMo 3 Translate 2B",
        repository: Repository::model(
            "pfnet/plamo-3-translate-2b-GGUF",
            "caf0267797e8a4ae418e7d8c480746be2ea6040c",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "plamo-3-translate-2b-Q4_K_M.gguf"),
            Quantization::new("Q2_K", "Q2_K", "plamo-3-translate-2b-Q2_K.gguf"),
            Quantization::new("Q3_K_M", "Q3_K_M", "plamo-3-translate-2b-Q3_K_M.gguf"),
            Quantization::new("Q4_0", "Q4_0", "plamo-3-translate-2b-Q4_0.gguf"),
        ],
        projector: None,
        markup: None,
        kind: Some(TRANSLATION),
        sampling: GREEDY,
        languages: None,
    },
    Entry {
        id: "plamo-3-translate-8b",
        name: "PLaMo 3 Translate 8B",
        repository: Repository::model(
            "pfnet/plamo-3-translate-8b-GGUF",
            "724c63780fbdbd821c86d7b3378a630b10176246",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "plamo-3-translate-8b-Q4_K_M.gguf"),
            Quantization::new("Q2_K", "Q2_K", "plamo-3-translate-8b-Q2_K.gguf"),
            Quantization::new("Q3_K_M", "Q3_K_M", "plamo-3-translate-8b-Q3_K_M.gguf"),
        ],
        projector: None,
        markup: None,
        kind: Some(TRANSLATION),
        sampling: GREEDY,
        languages: None,
    },
    Entry {
        id: "plamo-3-translate-31b",
        name: "PLaMo 3 Translate 31B",
        repository: Repository::model(
            "pfnet/plamo-3-translate-31b-GGUF",
            "7d170d025221a9301f2eec5e38cb3d2361814339",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "plamo-3-translate-31b-Q4_K_M.gguf"),
            Quantization::new("Q2_K", "Q2_K", "plamo-3-translate-31b-Q2_K.gguf"),
            Quantization::new("Q3_K_M", "Q3_K_M", "plamo-3-translate-31b-Q3_K_M.gguf"),
        ],
        projector: None,
        markup: None,
        kind: Some(TRANSLATION),
        sampling: GREEDY,
        languages: None,
    },
    Entry {
        id: "sakura-14b-v2.0-beta1",
        name: "Sakura 14B v2.0 Beta 1",
        repository: Repository::model(
            "SakuraLLM/Sakura-14B-Qwen3-v2.0beta1-GGUF",
            "9f7a7de1a1d6a7cba69c8cbc9b8c781b3fe49a7b",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "sakura-14b-qwen3-v2.0beta1-q4km.gguf"),
            Quantization::new("IQ4_XS", "IQ4_XS", "sakura-14b-qwen3-v2.0beta1-iq4xs.gguf"),
            Quantization::new("Q6_K", "Q6_K", "sakura-14b-qwen3-v2.0beta1-q6k.gguf"),
        ],
        projector: None,
        markup: Some(&markup::SAKURA),
        kind: Some(TRANSLATION),
        // SakuraLLM's settings for its models.
        sampling: Sampling {
            temperature: Some(0.1),
            top_p: Some(0.3),
            ..GREEDY
        },
        languages: Some(&["zh-CN"]),
    },
    Entry {
        id: "qingqiu-mt-9b",
        name: "Qingqiu-MT 9B",
        repository: Repository::model(
            "mradermacher/Qingqiu-MT-9B-GGUF",
            "f0912f7c759e0da84a5ee0a8e588899b4314ee7d",
        ),
        quantizations: &[
            Quantization::new("Q4_K_M", "Q4_K_M", "Qingqiu-MT-9B.Q4_K_M.gguf"),
            Quantization::new("Q2_K", "Q2_K", "Qingqiu-MT-9B.Q2_K.gguf"),
            Quantization::new("Q3_K_S", "Q3_K_S", "Qingqiu-MT-9B.Q3_K_S.gguf"),
            Quantization::new("Q3_K_M", "Q3_K_M", "Qingqiu-MT-9B.Q3_K_M.gguf"),
            Quantization::new("Q3_K_L", "Q3_K_L", "Qingqiu-MT-9B.Q3_K_L.gguf"),
            Quantization::new("IQ4_XS", "IQ4_XS", "Qingqiu-MT-9B.IQ4_XS.gguf"),
            Quantization::new("Q4_K_S", "Q4_K_S", "Qingqiu-MT-9B.Q4_K_S.gguf"),
            Quantization::new("Q5_K_S", "Q5_K_S", "Qingqiu-MT-9B.Q5_K_S.gguf"),
            Quantization::new("Q5_K_M", "Q5_K_M", "Qingqiu-MT-9B.Q5_K_M.gguf"),
            Quantization::new("Q6_K", "Q6_K", "Qingqiu-MT-9B.Q6_K.gguf"),
            Quantization::new("Q8_0", "Q8_0", "Qingqiu-MT-9B.Q8_0.gguf"),
            Quantization::new("F16", "F16", "Qingqiu-MT-9B.f16.gguf"),
        ],
        projector: None,
        markup: Some(&markup::FUNCTION_TAGS),
        kind: Some(TRANSLATION),
        // The card's settings.
        sampling: Sampling {
            temperature: Some(0.3),
            top_p: Some(0.9),
            top_k: Some(20),
            repeat_penalty: Some(1.05),
            ..GREEDY
        },
        languages: None,
    },
    // sorryhyun's manga fine-tune, whose source its card names.
    Entry {
        id: "paddleocr-vl-1.8-manga",
        name: "PaddleOCR-VL 1.8 Manga",
        repository: Repository::model(
            "mayocream/PaddleOCR-VL-1.8-manga-GGUF",
            "38104d2df756eb4b6c5846be831dc70ae2322416",
        ),
        quantizations: &[Quantization::new(
            "BF16",
            "BF16",
            "PaddleOCR-VL-1.8-manga-BF16.gguf",
        )],
        projector: Some("mmproj-PaddleOCR-VL-1.8-manga-BF16.gguf"),
        markup: None,
        kind: Some(OCR),
        sampling: GREEDY,
        languages: None,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_unique_and_complete() {
        for (index, entry) in MODELS.iter().enumerate() {
            assert!(!MODELS[..index].iter().any(|other| other.id == entry.id));
            assert!(!entry.quantizations.is_empty());
            for (index, quantization) in entry.quantizations.iter().enumerate() {
                assert!(quantization.files().all(|file| !file.is_empty()));
                assert!(
                    !entry.quantizations[..index]
                        .iter()
                        .any(|other| other.id == quantization.id)
                );
            }
        }
    }
}
