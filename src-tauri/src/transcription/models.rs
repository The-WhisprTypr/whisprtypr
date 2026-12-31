use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParakeetFile {
    pub filename: &'static str,
    pub url: &'static str,
}

/// Every model that runs on this computer.
pub const LOCAL_MODEL_IDS: &[&str] = &[
    "tiny",
    "base",
    "small",
    "medium",
    "large",
    "large-v3",
    "large-v3-turbo",
    "tiny.en",
    "base.en",
    "small.en",
    "medium.en",
    "distil-small.en",
    "medium-bn",
    "parakeet-v2",
    "parakeet-v3",
    "qwen3-asr-0.6b",
    "qwen3-asr-1.7b",
    "cohere-transcribe",
    "tinyasr",
];

/// Checksum of single files that do not come from the makers of the model themselves.
pub fn get_model_sha256(model_id: &str) -> Option<&'static str> {
    match model_id {
        "medium-bn" => Some("2c64c7f1e2c8f2417ed1fe5b78c7238933c00a2cdc2ef33e7087a95475256605"),
        _ => None,
    }
}

/// The files of a model that consists of several.
pub fn get_directory_files(model_id: &str) -> Option<&'static [ParakeetFile]> {
    get_parakeet_files(model_id)
        .or_else(|| get_qwen3_asr_files(model_id))
        .or_else(|| get_cohere_files(model_id))
}

/// Size of the big files of such a model, to notice a download that was cut off.
pub fn get_weight_sizes(model_id: &str) -> &'static [(&'static str, u64)] {
    match model_id {
        "qwen3-asr-0.6b" => &[("model.safetensors", 1_800_000_000)],
        "qwen3-asr-1.7b" => &[
            ("model-00001-of-00002.safetensors", 4_220_320_824),
            ("model-00002-of-00002.safetensors", 478_200_688),
        ],
        "cohere-transcribe" => &[
            ("cohere-encoder.int8.onnx.data", 2_732_687_328),
            ("cohere-decoder.int8.onnx", 153_250_705),
        ],
        _ => &[],
    }
}

pub fn get_model_url(model_id: &str) -> Option<String> {
    let base = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";
    let distil_base = "https://huggingface.co/distil-whisper";

    match model_id {
        "tiny" => Some(format!("{}/ggml-tiny.bin", base)),
        "base" => Some(format!("{}/ggml-base.bin", base)),
        "small" => Some(format!("{}/ggml-small.bin", base)),
        "medium" => Some(format!("{}/ggml-medium.bin", base)),
        "large-v2" => Some(format!("{}/ggml-large-v2.bin", base)),
        "large-v3" => Some(format!("{}/ggml-large-v3.bin", base)),
        "large-v3-turbo" => Some(format!("{}/ggml-large-v3-turbo.bin", base)),

        "tiny.en" => Some(format!("{}/ggml-tiny.en.bin", base)),
        "base.en" => Some(format!("{}/ggml-base.en.bin", base)),
        "small.en" => Some(format!("{}/ggml-small.en.bin", base)),
        "medium.en" => Some(format!("{}/ggml-medium.en.bin", base)),

        "distil-small.en" => Some(format!(
            "{}/distil-small.en/resolve/main/ggml-distil-small.en.bin",
            distil_base
        )),

        // Whisper Medium trained on Bangla by tugstugi for Bengali.AI (Apache 2.0).
        "medium-bn" => Some(
            "https://huggingface.co/winshades/bengaliai-whisper-medium-ggml/resolve/main/ggml-bengaliai-whisper-medium-q5_0.bin"
                .to_string(),
        ),
        "large" => Some(format!("{}/ggml-large-v3.bin", base)),

        _ => None,
    }
}

pub fn get_parakeet_files(model_id: &str) -> Option<&'static [ParakeetFile]> {
    const V3_FILES: &[ParakeetFile] = &[
        ParakeetFile {
            filename: "encoder-model.int8.onnx",
            url: concat!(
                "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/main",
                "/encoder-model.int8.onnx"
            ),
        },
        ParakeetFile {
            filename: "decoder_joint-model.int8.onnx",
            url: concat!(
                "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/main",
                "/decoder_joint-model.int8.onnx"
            ),
        },
        ParakeetFile {
            filename: "nemo128.onnx",
            url: concat!(
                "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/main",
                "/nemo128.onnx"
            ),
        },
        ParakeetFile {
            filename: "vocab.txt",
            url: concat!(
                "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v3-onnx/resolve/main",
                "/vocab.txt"
            ),
        },
    ];

    const V2_FILES: &[ParakeetFile] = &[
        ParakeetFile {
            filename: "encoder-model.int8.onnx",
            url: concat!(
                "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v2-onnx/resolve/main",
                "/encoder-model.int8.onnx"
            ),
        },
        ParakeetFile {
            filename: "decoder_joint-model.int8.onnx",
            url: concat!(
                "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v2-onnx/resolve/main",
                "/decoder_joint-model.int8.onnx"
            ),
        },
        ParakeetFile {
            filename: "nemo128.onnx",
            url: concat!(
                "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v2-onnx/resolve/main",
                "/nemo128.onnx"
            ),
        },
        ParakeetFile {
            filename: "vocab.txt",
            url: concat!(
                "https://huggingface.co/istupakov/parakeet-tdt-0.6b-v2-onnx/resolve/main",
                "/vocab.txt"
            ),
        },
    ];

    match model_id {
        "parakeet-v3" => Some(V3_FILES),
        "parakeet-v2" => Some(V2_FILES),
        _ => None,
    }
}

pub fn get_qwen3_asr_files(model_id: &str) -> Option<&'static [ParakeetFile]> {
    const QWEN3_ASR_06B_FILES: &[ParakeetFile] = &[
        ParakeetFile {
            filename: "chat_template.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-0.6B/resolve/main/chat_template.json",
        },
        ParakeetFile {
            filename: "config.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-0.6B/resolve/main/config.json",
        },
        ParakeetFile {
            filename: "generation_config.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-0.6B/resolve/main/generation_config.json",
        },
        ParakeetFile {
            filename: "merges.txt",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-0.6B/resolve/main/merges.txt",
        },
        ParakeetFile {
            filename: "model.safetensors",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-0.6B/resolve/main/model.safetensors",
        },
        ParakeetFile {
            filename: "preprocessor_config.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-0.6B/resolve/main/preprocessor_config.json",
        },
        ParakeetFile {
            filename: "tokenizer_config.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-0.6B/resolve/main/tokenizer_config.json",
        },
        ParakeetFile {
            filename: "vocab.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-0.6B/resolve/main/vocab.json",
        },
    ];

    const QWEN3_ASR_17B_FILES: &[ParakeetFile] = &[
        ParakeetFile {
            filename: "chat_template.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-1.7B/resolve/main/chat_template.json",
        },
        ParakeetFile {
            filename: "config.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-1.7B/resolve/main/config.json",
        },
        ParakeetFile {
            filename: "generation_config.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-1.7B/resolve/main/generation_config.json",
        },
        ParakeetFile {
            filename: "merges.txt",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-1.7B/resolve/main/merges.txt",
        },
        ParakeetFile {
            filename: "model.safetensors.index.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-1.7B/resolve/main/model.safetensors.index.json",
        },
        ParakeetFile {
            filename: "model-00001-of-00002.safetensors",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-1.7B/resolve/main/model-00001-of-00002.safetensors",
        },
        ParakeetFile {
            filename: "model-00002-of-00002.safetensors",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-1.7B/resolve/main/model-00002-of-00002.safetensors",
        },
        ParakeetFile {
            filename: "preprocessor_config.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-1.7B/resolve/main/preprocessor_config.json",
        },
        ParakeetFile {
            filename: "tokenizer_config.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-1.7B/resolve/main/tokenizer_config.json",
        },
        ParakeetFile {
            filename: "vocab.json",
            url: "https://huggingface.co/Qwen/Qwen3-ASR-1.7B/resolve/main/vocab.json",
        },
    ];

    match model_id {
        "qwen3-asr-0.6b" => Some(QWEN3_ASR_06B_FILES),
        "qwen3-asr-1.7b" => Some(QWEN3_ASR_17B_FILES),
        _ => None,
    }
}

/// Cohere Transcribe (Apache 2.0) as an 8-bit ONNX export.
pub fn get_cohere_files(model_id: &str) -> Option<&'static [ParakeetFile]> {
    const COHERE_FILES: &[ParakeetFile] = &[
        ParakeetFile {
            filename: "cohere-encoder.int8.onnx",
            url: "https://huggingface.co/tristanripke/cohere-transcribe-onnx-int8/resolve/main/cohere-encoder.int8.onnx",
        },
        ParakeetFile {
            filename: "cohere-encoder.int8.onnx.data",
            url: "https://huggingface.co/tristanripke/cohere-transcribe-onnx-int8/resolve/main/cohere-encoder.int8.onnx.data",
        },
        ParakeetFile {
            filename: "cohere-decoder.int8.onnx",
            url: "https://huggingface.co/tristanripke/cohere-transcribe-onnx-int8/resolve/main/cohere-decoder.int8.onnx",
        },
        ParakeetFile {
            filename: "tokens.txt",
            url: "https://huggingface.co/tristanripke/cohere-transcribe-onnx-int8/resolve/main/tokens.txt",
        },
    ];
    (model_id == "cohere-transcribe").then_some(COHERE_FILES)
}

pub fn get_model_filename(model_id: &str) -> String {
    match model_id {
        "qwen3-asr-0.6b" | "qwen3-asr-1.7b" | "cohere-transcribe" => model_id.to_string(),
        "medium-bn" => "ggml-bengaliai-whisper-medium-q5_0.bin".to_string(),
        "tinyasr" => "tinyasr".to_string(),
        "parakeet-v3" => "parakeet-tdt-0.6b-v3-int8".to_string(),
        "parakeet-v2" => "parakeet-tdt-0.6b-v2-int8".to_string(),
        "distil-small.en" => "ggml-distil-small.en.bin".to_string(),
        "tiny.en" => "ggml-tiny.en.bin".to_string(),
        "base.en" => "ggml-base.en.bin".to_string(),
        "small.en" => "ggml-small.en.bin".to_string(),
        "medium.en" => "ggml-medium.en.bin".to_string(),
        _ => format!("ggml-{}.bin", model_id),
    }
}
