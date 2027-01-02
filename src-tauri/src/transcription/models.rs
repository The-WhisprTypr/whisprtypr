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
    "parakeet-v2",
    "parakeet-v3",
    "qwen3-asr-0.6b",
    "qwen3-asr-1.7b",
    "cohere-transcribe",
    "tinyasr",
];

/// Checksums of files that do not come from the makers of the model themselves.
pub fn get_file_sha256(filename: &str) -> Option<&'static str> {
    match filename {
        // The built-in AI; the only file with this name.
        "model.onnx" => Some("d93222c672992a398eeea3a4a1ca025738efd9a18ba5f1691419ff8ae23a8e75"),
        crate::translation::local::WEIGHTS => Some("37091c733ba66c503b126da54746dc23125550ef47a383580d63efa74af0991b"),
        crate::translation::local::WEIGHTS_DATA => {
            Some("5e3a97e89fadc4d968717ffa647266ba1617b1951d571d3e927ae2fa8c35dc30")
        }
        "cohere-encoder.int8.onnx" => {
            Some("58386cad715aa0ab30aaa118a479e43115380c114bd180178a0d110434991a54")
        }
        "cohere-encoder.int8.onnx.data" => {
            Some("c115cacd07bef2c5d6bbfa800bb38e6f025ecbfbd220b81b711f0eef8cc28578")
        }
        "cohere-decoder.int8.onnx" => {
            Some("8372ca6c8ff4db8b916ca3592f5c757a715e691b9edec751ba19b29fc854baf9")
        }
        _ => None,
    }
}

/// The files of a model that consists of several.
pub fn get_directory_files(model_id: &str) -> Option<&'static [ParakeetFile]> {
    get_parakeet_files(model_id)
        .or_else(|| get_qwen3_asr_files(model_id))
        .or_else(|| get_cohere_files(model_id))
        .or_else(|| get_editor_files(model_id))
        .or_else(|| get_translator_files(model_id))
}

/// Size of the big files of such a model, to notice a download that was cut off.
pub fn get_weight_sizes(model_id: &str) -> &'static [(&'static str, u64)] {
    match model_id {
        crate::ai_formatting::local::MODEL_ID => &[("model.onnx", 617_687_478)],
        crate::translation::local::MODEL_ID => &[(crate::translation::local::WEIGHTS_DATA, 1_254_087_168)],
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

/// The built-in AI for clean-up. It is no speech model, so it is not in `LOCAL_MODEL_IDS`.
pub fn get_editor_files(model_id: &str) -> Option<&'static [ParakeetFile]> {
    const EDITOR_FILES: &[ParakeetFile] = &[
        ParakeetFile {
            filename: "config.json",
            url: "https://huggingface.co/onnx-community/Qwen3-0.6B-ONNX/resolve/79346d370dfae34801d26993fda9ae2372900fd0/config.json",
        },
        ParakeetFile {
            filename: "tokenizer.json",
            url: "https://huggingface.co/onnx-community/Qwen3-0.6B-ONNX/resolve/79346d370dfae34801d26993fda9ae2372900fd0/tokenizer.json",
        },
        ParakeetFile {
            filename: "model.onnx",
            url: "https://huggingface.co/onnx-community/Qwen3-0.6B-ONNX/resolve/79346d370dfae34801d26993fda9ae2372900fd0/onnx/model_int8.onnx",
        },
    ];
    (model_id == crate::ai_formatting::local::MODEL_ID).then_some(EDITOR_FILES)
}

/// Tencent's Hy-MT3 1.8B (Apache 2.0) as a 4-bit ONNX export. No speech model either.
pub fn get_translator_files(model_id: &str) -> Option<&'static [ParakeetFile]> {
    use crate::translation::local::{MODEL_ID, WEIGHTS, WEIGHTS_DATA};
    const TRANSLATOR_FILES: &[ParakeetFile] = &[
        ParakeetFile { filename: "config.json", url: "https://huggingface.co/jiangzhuo9357/Hy-MT3-1.8B-ONNX/resolve/5bc389db67150da9941357d756d684b56cb1b53e/config.json" },
        ParakeetFile { filename: "tokenizer.json", url: "https://huggingface.co/jiangzhuo9357/Hy-MT3-1.8B-ONNX/resolve/5bc389db67150da9941357d756d684b56cb1b53e/tokenizer.json" },
        ParakeetFile { filename: "LICENSE.txt", url: "https://huggingface.co/jiangzhuo9357/Hy-MT3-1.8B-ONNX/resolve/5bc389db67150da9941357d756d684b56cb1b53e/LICENSE.txt" },
        ParakeetFile { filename: "NOTICE", url: "https://huggingface.co/jiangzhuo9357/Hy-MT3-1.8B-ONNX/resolve/5bc389db67150da9941357d756d684b56cb1b53e/NOTICE" },
        ParakeetFile { filename: WEIGHTS, url: "https://huggingface.co/jiangzhuo9357/Hy-MT3-1.8B-ONNX/resolve/5bc389db67150da9941357d756d684b56cb1b53e/onnx/model_q4.onnx" },
        ParakeetFile { filename: WEIGHTS_DATA, url: "https://huggingface.co/jiangzhuo9357/Hy-MT3-1.8B-ONNX/resolve/5bc389db67150da9941357d756d684b56cb1b53e/onnx/model_q4.onnx_data" },
    ];
    (model_id == MODEL_ID).then_some(TRANSLATOR_FILES)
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
        "qwen3-asr-0.6b" | "qwen3-asr-1.7b" | "cohere-transcribe" | crate::ai_formatting::local::MODEL_ID | crate::translation::local::MODEL_ID => model_id.to_string(),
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
