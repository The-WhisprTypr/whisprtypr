use crate::audio::resample::Resampler;
use crate::utils::AUDIO_TARGET_SAMPLE_RATE;
use crate::utils::MAX_FILE_AUDIO_SAMPLES;
use crate::utils::MAX_FILE_TRANSCRIPTION_SECONDS;
use std::path::Path;

pub fn read_audio_file(file_path: &Path) -> Result<Vec<f32>, String> {
    use std::fs::File;
    use symphonia::core::audio::SampleBuffer;
    use symphonia::core::codecs::DecoderOptions;
    use symphonia::core::formats::FormatOptions;
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::meta::MetadataOptions;
    use symphonia::core::probe::Hint;

    let file = File::open(file_path).map_err(|e| format!("Failed to open file: {}", e))?;

    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = file_path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let probed = symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .map_err(|e| format!("Failed to probe audio format: {}", e))?;

    let mut format = probed.format;

    let track = format
        .tracks()
        .iter()
        // A video track comes first in most MP4, MOV and WebM files.
        .find(|t| codecs().get_codec(t.codec_params.codec).is_some())
        .ok_or_else(|| "No audio track in a supported format was found".to_string())?;

    let track_id = track.id;
    let mut decoder = codecs()
        .make(&track.codec_params, &DecoderOptions::default())
        .map_err(|e| format!("Failed to create decoder: {}", e))?;

    let mut samples =
        Vec::with_capacity((AUDIO_TARGET_SAMPLE_RATE as usize * 60).min(MAX_FILE_AUDIO_SAMPLES));
    // Built from the first decoded packet: the container header is often wrong or silent about
    // the channel count (iPhone voice memos) and the sample rate (HE-AAC).
    let mut resampler: Option<(u32, Resampler)> = None;

    loop {
        let packet = match format.next_packet() {
            Ok(packet) => packet,
            Err(symphonia::core::errors::Error::IoError(ref e))
                if e.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break
            }
            Err(symphonia::core::errors::Error::ResetRequired) => {
                decoder.reset();
                continue;
            }
            Err(e) => return Err(format!("Failed to read packet: {}", e)),
        };

        if packet.track_id() != track_id {
            continue;
        }

        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(symphonia::core::errors::Error::DecodeError(_)) => continue,
            Err(e) => return Err(format!("Failed to decode: {}", e)),
        };

        let spec = *decoded.spec();
        let duration = decoded.capacity() as u64;
        let mut sample_buf = SampleBuffer::<f32>::new(duration, spec);
        sample_buf.copy_interleaved_ref(decoded);

        let mono = interleaved_to_mono(sample_buf.samples(), spec.channels.count());

        if resampler.as_ref().map(|(rate, _)| *rate) != Some(spec.rate) {
            resampler = Some((
                spec.rate,
                Resampler::new(spec.rate, AUDIO_TARGET_SAMPLE_RATE),
            ));
        }
        let mut normalized = Vec::with_capacity(mono.len());
        if let Some((_, resampler)) = resampler.as_mut() {
            resampler.process(&mono, &mut normalized);
        }

        append_audio_samples_with_limit(&mut samples, &normalized, MAX_FILE_AUDIO_SAMPLES)?;
    }

    if let Some((_, mut resampler)) = resampler {
        let mut tail = Vec::new();
        resampler.finish(&mut tail);
        let room = MAX_FILE_AUDIO_SAMPLES.saturating_sub(samples.len());
        samples.extend(tail.into_iter().take(room));
    }

    if samples.is_empty() {
        return Err("The file has no audio that could be decoded".to_string());
    }

    Ok(samples)
}

/// Symphonia's own decoders plus Opus.
fn codecs() -> &'static symphonia::core::codecs::CodecRegistry {
    use std::sync::OnceLock;
    use symphonia::core::codecs::CodecRegistry;

    static CODECS: OnceLock<CodecRegistry> = OnceLock::new();
    CODECS.get_or_init(|| {
        let mut registry = CodecRegistry::new();
        symphonia::default::register_enabled_codecs(&mut registry);
        registry.register_all::<symphonia_adapter_libopus::OpusDecoder>();
        registry
    })
}

pub fn append_audio_samples_with_limit(
    target: &mut Vec<f32>,
    source: &[f32],
    max_samples: usize,
) -> Result<(), String> {
    let remaining = max_samples.saturating_sub(target.len());
    if source.len() > remaining {
        return Err(format!(
            "Audio is too long. Maximum supported duration is {} minutes.",
            MAX_FILE_TRANSCRIPTION_SECONDS / 60
        ));
    }

    target.extend_from_slice(source);
    Ok(())
}

pub fn interleaved_to_mono(samples: &[f32], channels: usize) -> Vec<f32> {
    if channels > 1 {
        samples
            .chunks(channels)
            .map(|chunk| chunk.iter().sum::<f32>() / channels as f32)
            .collect()
    } else {
        samples.to_vec()
    }
}

/// Split long audio at pauses. Pieces are up to `chunk` samples long, and at most `search` shorter
/// because of the pause. The last piece can have up to `last` samples.
pub fn split_at_pauses(samples: &[f32], chunk: usize, search: usize, last: usize) -> Vec<&[f32]> {
    const FRAME: usize = 1_600; // 100 ms
    const PAUSE_FRAMES: usize = 3;
    let mut chunks = Vec::new();
    let mut rest = samples;
    while rest.len() > last.max(chunk) {
        let levels: Vec<f32> = rest[chunk.saturating_sub(search)..chunk]
            .chunks_exact(FRAME)
            .map(|frame| frame.iter().map(|s| s * s).sum())
            .collect();
        // Quiet for 300 ms, not just the gap inside a word. The latest of equally quiet places.
        let quietest = levels
            .windows(PAUSE_FRAMES)
            .enumerate()
            .rev()
            .min_by(|(_, a), (_, b)| a.iter().sum::<f32>().total_cmp(&b.iter().sum()))
            .map_or(chunk, |(index, _)| {
                chunk.saturating_sub(search) + index * FRAME + PAUSE_FRAMES * FRAME / 2
            });
        let (head, tail) = rest.split_at(quietest.max(1));
        chunks.push(head);
        rest = tail;
    }
    chunks.push(rest);
    chunks
}

/// True when no part of the audio is louder than the noise floor of a muted microphone.
/// Whisper invents words such as "you" or "Thank you" when it is given silence.
pub fn is_silent(samples: &[f32]) -> bool {
    const FRAME: usize = 480; // 30 ms
    const THRESHOLD: f32 = 0.0008; // about -62 dBFS
    samples.chunks(FRAME).all(|frame| {
        let energy: f32 = frame.iter().map(|s| s * s).sum();
        (energy / frame.len() as f32).sqrt() < THRESHOLD
    })
}
