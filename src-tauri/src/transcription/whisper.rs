use std::path::Path;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

#[derive(Debug)]
pub struct WhisperTranscriber {
    pub(crate) ctx: WhisperContext,
    pub(crate) language: String,
    pub(crate) model_id: String,
}

impl WhisperTranscriber {
    pub fn new(model_id: &str, model_path: &str, language: &str) -> Result<Self, String> {
        if !Path::new(model_path).exists() {
            return Err(format!("Model file not found: {}", model_path));
        }

        let mut ctx_params = WhisperContextParameters::default();

        // On macOS x86_64 (Intel), Metal GPU may be unavailable (VMs, older
        // hardware without a discrete GPU). whisper.cpp / ggml-metal calls
        // MTLCreateSystemDefaultDevice() which returns NULL in those cases,
        // causing a null-pointer dereference (SIGSEGV). Disable GPU and
        // flash_attn on Intel Macs to safely fall back to CPU inference.
        #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
        {
            ctx_params.use_gpu(false);
            ctx_params.flash_attn(false);
            log::info!("Whisper: GPU disabled on Intel Mac — using CPU inference");
        }
        #[cfg(not(all(target_os = "macos", target_arch = "x86_64")))]
        {
            ctx_params.flash_attn(true);
        }

        let ctx = WhisperContext::new_with_params(model_path, ctx_params)
            .map_err(|e| format!("Failed to load Whisper model: {}", e))?;

        Ok(Self {
            ctx,
            language: language.to_string(),
            model_id: model_id.to_string(),
        })
    }

    pub fn transcribe(&self, audio_samples: &[f32]) -> Result<String, String> {
        super::in_pieces(audio_samples, |piece| self.run(piece, None))
    }

    /// Whisper always works through 30 seconds, however short the speech is. Letting it look only
    /// at the part that holds audio is several times faster, which live dictation needs. It gets
    /// stuck more often that way, so the caller has to check for that.
    pub fn transcribe_live(&self, audio_samples: &[f32]) -> Result<String, String> {
        const POSITIONS_PER_SECOND: usize = 50;
        const MARGIN_SECONDS: usize = 2;
        let positions = audio_samples.len() * POSITIONS_PER_SECOND / 16_000
            + MARGIN_SECONDS * POSITIONS_PER_SECOND;
        // 0 means all of the 1500 positions.
        self.run(audio_samples, Some(if positions < 1500 { positions as i32 } else { 0 }))
    }

    /// `live`: how much of the 30 seconds to look at.
    fn run(&self, audio_samples: &[f32], live: Option<i32>) -> Result<String, String> {
        if audio_samples.is_empty() {
            return Err("No audio samples to transcribe".to_string());
        }

        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });

        // whisper.cpp assumes English unless it is told to detect the language.
        if self.language.is_empty() || self.language == "auto" {
            params.set_language(Some("auto"));
        } else {
            params.set_language(Some(&self.language));
        }

        params.set_translate(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_print_special(false);
        params.set_token_timestamps(false);
        // Whisper hears 30 seconds at a time and uses its timestamps to decide where the next
        // window starts. Without them, or with a cap on tokens per segment, the rest of a window
        // is thrown away as soon as the first segment ends.
        params.set_no_timestamps(false);
        params.set_no_context(true);
        params.set_suppress_blank(true);
        params.set_suppress_nst(true);
        params.set_audio_ctx(live.unwrap_or(0));

        let num_threads = std::thread::available_parallelism()
            .map(|p| p.get() as i32)
            .unwrap_or(4);
        params.set_n_threads(num_threads);
        // Retry with a higher temperature when a window comes out as a repeating loop.
        params.set_entropy_thold(2.4);
        params.set_temperature(0.0);
        params.set_temperature_inc(0.2);
        if live.is_some() {
            // Guessing again at a higher temperature is what turns a second of speech into a long
            // loop. The next reading comes in a moment and knows more.
            params.set_temperature_inc(0.0);
            // Far more than anyone can say, but it ends a loop early.
            params.set_max_tokens((audio_samples.len() / 16_000 * 30 + 30) as i32);
        }
        params.set_length_penalty(1.0);

        let mut state = self
            .ctx
            .create_state()
            .map_err(|e| format!("Failed to create Whisper state: {}", e))?;

        state
            .full(params, audio_samples)
            .map_err(|e| format!("Transcription failed: {}", e))?;

        let num_segments = state.full_n_segments();
        let mut result = String::with_capacity((num_segments as usize).saturating_mul(128));
        for i in 0..num_segments {
            if let Some(segment) = state.get_segment(i) {
                let text = segment
                    .to_str_lossy()
                    .map_err(|e| format!("Failed to get segment text: {}", e))?;
                let text = text.trim();
                if !text.is_empty() {
                    if !result.is_empty() {
                        result.push(' ');
                    }
                    result.push_str(text);
                }
            }
        }

        Ok(result)
    }

    pub fn set_language(&mut self, language: &str) {
        self.language = language.to_string();
    }
}
