use std::path::Path;
use tinyasr::{Models, Transcription, Word, DEFAULT_BEAM, SAMPLE_RATE};

pub const TINYASR_MODEL_ID: &str = "tinyasr";
pub const TINYASR_DEFAULT_LANGUAGE: &str = "en";
pub const TINYASR_VAD_FILE: &str = "silero_vad.onnx";

/// Pinned so that a later upstream format change cannot break installed apps.
pub const TINYASR_BASE_URL: &str =
    "https://huggingface.co/TelegramMessenger/TinyASR/resolve/444b8ff30da9237f4b0e9532bf483d158dde40cb/models";

/// Audio is fed in pieces so that long files do not need a second full copy.
const PUSH_SAMPLES: usize = SAMPLE_RATE as usize * 10;

/// A stretch this long without words is decoded again, see `transcribe`.
const RETRY_GAP_SECONDS: f32 = 5.0;

/// (app language code, code inside the model file, language pack)
const LANGUAGES: &[(&str, &str, &str)] = &[
    ("en", "en", "en-ru-uk"),
    ("ru", "ru", "en-ru-uk"),
    ("uk", "uk", "en-ru-uk"),
    ("es", "es", "en-es-it-pt"),
    ("it", "it", "en-es-it-pt"),
    ("pt", "pt", "en-es-it-pt"),
    ("fr", "fr", "fr-de"),
    ("de", "de", "fr-de"),
    ("bn", "bn", "bn"),
    ("hi", "hi", "hi-mr-ur"),
    ("mr", "mr", "hi-mr-ur"),
    ("ur", "ur", "hi-mr-ur"),
    ("ar", "ar", "ar"),
    ("zh", "zh-Hans", "zh"),
    ("yue", "yue", "yue"),
    ("ja", "ja", "ja"),
    ("ko", "ko", "ko"),
    ("vi", "vi", "vi"),
    ("id", "id", "id-ms"),
    ("ms", "ms", "id-ms"),
    ("th", "th", "th-lo"),
    ("lo", "lo", "th-lo"),
    ("km", "km", "en-km"),
    ("my", "my", "my"),
    ("tr", "tr", "tr-az"),
    ("az", "az", "tr-az"),
    ("fa", "fa", "fa"),
    ("he", "he", "he"),
    ("ku", "ku-Kurmanji", "ku"),
    ("ckb", "ku-Sorani", "ku"),
    ("gu", "gu", "gu-bn-pa-si-or-as"),
    ("pa", "pa", "gu-bn-pa-si-or-as"),
    ("si", "si", "gu-bn-pa-si-or-as"),
    ("or", "or", "gu-bn-pa-si-or-as"),
    ("as", "as", "gu-bn-pa-si-or-as"),
    ("ta", "ta", "ta-te-kn-ml"),
    ("te", "te", "ta-te-kn-ml"),
    ("kn", "kn", "ta-te-kn-ml"),
    ("ml", "ml", "ta-te-kn-ml"),
    ("pl", "pl", "pl-cs-sk"),
    ("cs", "cs", "pl-cs-sk"),
    ("sk", "sk", "pl-cs-sk"),
    ("nl", "nl", "nl-sv-no-da-is-af"),
    ("sv", "sv", "nl-sv-no-da-is-af"),
    ("no", "no-Bokmål", "nl-sv-no-da-is-af"),
    ("nn", "no-Nynorsk", "nl-sv-no-da-is-af"),
    ("da", "da", "nl-sv-no-da-is-af"),
    ("is", "is", "nl-sv-no-da-is-af"),
    ("af", "af", "nl-sv-no-da-is-af"),
    ("ro", "ro", "ro-sq"),
    ("sq", "sq", "ro-sq"),
    ("hu", "hu", "hu-fi-et"),
    ("fi", "fi", "hu-fi-et"),
    ("et", "et", "hu-fi-et"),
    ("lt", "lt", "lt-lv"),
    ("lv", "lv", "lt-lv"),
    ("bg", "bg", "bg-sr-hr-bs-sl-mk"),
    ("sr", "sr", "bg-sr-hr-bs-sl-mk"),
    ("hr", "hr", "bg-sr-hr-bs-sl-mk"),
    ("bs", "bs", "bg-sr-hr-bs-sl-mk"),
    ("sl", "sl", "bg-sr-hr-bs-sl-mk"),
    ("mk", "mk", "bg-sr-hr-bs-sl-mk"),
    ("el", "el", "el"),
    ("be", "be", "be"),
    ("ka", "ka", "ka-hy"),
    ("hy", "hy", "ka-hy"),
    ("kk", "kk", "kk-ky"),
    ("ky", "ky", "kk-ky"),
    ("uz", "uz-Latn", "uz"),
    ("tk", "tk", "tk"),
    ("tg", "tg", "tg"),
    ("tt", "tt", "tt-ba"),
    ("ba", "ba", "tt-ba"),
    ("mn", "mn", "mn"),
    ("am", "am", "am"),
];

/// The language pack that recognizes `language`, or `None` if TinyASR does not support it.
pub fn tinyasr_pack(language: &str) -> Option<&'static str> {
    find_language(language).map(|(_, _, pack)| *pack)
}

pub fn tinyasr_languages() -> impl Iterator<Item = &'static str> {
    LANGUAGES.iter().map(|(code, _, _)| *code)
}

pub fn tinyasr_pack_filename(pack: &str) -> String {
    format!("{pack}.tzf")
}

fn find_language(language: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    LANGUAGES.iter().find(|(code, _, _)| *code == language)
}

/// More threads than fast cores slow TinyASR down, so stay well below the logical core count.
fn thread_count() -> usize {
    let logical = std::thread::available_parallelism().map_or(1, |n| n.get());
    (logical / 2).clamp(1, 4)
}

pub struct TinyAsrTranscriber {
    models: Models,
    pub(crate) language: String,
    pub(crate) model_id: String,
}

impl TinyAsrTranscriber {
    pub fn new(model_id: &str, model_path: &str, language: &str) -> Result<Self, String> {
        let pack = tinyasr_pack(language)
            .ok_or_else(|| format!("TinyASR does not support language '{}'", language))?;
        let model_dir = Path::new(model_path);

        let mut models = Models::load_file(
            model_dir.join(tinyasr_pack_filename(pack)),
            model_dir.join(TINYASR_VAD_FILE),
        )
        .map_err(|e| format!("Failed to load TinyASR language pack '{}': {}", pack, e))?;
        models.set_threads(thread_count());

        Ok(Self {
            models,
            language: language.to_string(),
            model_id: model_id.to_string(),
        })
    }

    pub fn transcribe(&self, audio_samples: &[f32]) -> Result<String, String> {
        if audio_samples.is_empty() {
            return Err("No audio samples to transcribe".to_string());
        }

        let words = self.decode(audio_samples, DEFAULT_BEAM)?;

        // On loud or noisy speech the beam search can drop up to 20 s at once and return no words
        // for it, while greedy decoding still recognizes it. Stretches without speech cost next to
        // nothing here because the voice detector skips them.
        let mut result = Vec::with_capacity(words.len());
        let mut covered_until = 0.0;
        let retry = |from: f32, to: f32, result: &mut Vec<Word>| -> Result<(), String> {
            let at =
                |seconds: f32| ((seconds * SAMPLE_RATE as f32) as usize).min(audio_samples.len());
            result.extend(self.decode(&audio_samples[at(from)..at(to)], 1)?);
            Ok(())
        };

        let duration = audio_samples.len() as f32 / SAMPLE_RATE as f32;
        if words.is_empty() {
            retry(0.0, duration, &mut result)?;
        } else {
            for word in words {
                if word.start - covered_until >= RETRY_GAP_SECONDS {
                    retry(covered_until, word.start, &mut result)?;
                }
                covered_until = word.end;
                result.push(word);
            }
            if duration - covered_until >= RETRY_GAP_SECONDS {
                retry(covered_until, duration, &mut result)?;
            }
        }

        Ok(join_words(&result))
    }

    fn decode(&self, audio_samples: &[f32], beam: usize) -> Result<Vec<Word>, String> {
        let code = find_language(&self.language)
            .map(|(_, code, _)| *code)
            .ok_or_else(|| format!("TinyASR does not support language '{}'", self.language))?;
        let mut transcription = Transcription::new(&self.models, code, beam)
            .map_err(|e| format!("TinyASR transcription failed: {}", e))?;

        let mut words = Vec::new();
        for samples in audio_samples.chunks(PUSH_SAMPLES) {
            transcription.push(samples);
            words.extend(transcription.by_ref().flatten());
        }
        transcription.finish();
        words.extend(transcription.flatten());
        Ok(words)
    }

    pub fn set_language(&mut self, language: &str) {
        self.language = language.to_string();
    }
}

fn join_words(words: &[Word]) -> String {
    let mut text = String::new();
    for word in words {
        if !text.is_empty() && !word.join {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, join: bool) -> Word {
        Word {
            text: text.to_string(),
            start: 0.0,
            end: 0.0,
            join,
        }
    }

    #[test]
    fn joins_words_with_spaces_only_where_the_script_uses_them() {
        assert_eq!(
            join_words(&[word("Hello,", false), word("world.", false)]),
            "Hello, world."
        );
        assert_eq!(join_words(&[word("你", false), word("好", true)]), "你好");
    }
}
