use crate::convert::to_mono;
use crate::error::{Result, SoundCoreError};
use crate::resample::{resample_pcm, resample_ratio, resample_to_length};
use crate::wav::{decode_wav, encode_wav_mono, PcmAudio};

pub const PITCH_OUTPUT_SAMPLE_RATE: u32 = 8_000;

pub fn pitch_convert(input: &[u8], pitch: i32) -> Result<Vec<u8>> {
    if !(1..=1000).contains(&pitch) {
        return Err(SoundCoreError::PitchOutOfRange);
    }

    let audio = decode_wav(input)?;
    let mono = to_mono(&audio);
    let shifted = pitch_shift_pcm(&mono, pitch);
    let resampled = resample_pcm(&shifted, PITCH_OUTPUT_SAMPLE_RATE);
    let wav = encode_wav_mono(&resampled, PITCH_OUTPUT_SAMPLE_RATE)?;
    if wav.is_empty() {
        return Err(SoundCoreError::EmptyOutput);
    }
    Ok(wav)
}

fn pitch_shift_pcm(audio: &PcmAudio, pitch: i32) -> PcmAudio {
    if pitch == 100 || audio.frame_count() == 0 {
        return audio.clone();
    }

    let factor = f64::from(pitch) / 100.0;
    let channels = usize::from(audio.channels);
    let mut samples = Vec::with_capacity(audio.samples.len());

    for ch in 0..channels {
        let channel: Vec<f32> = (0..audio.frame_count())
            .map(|frame| audio.samples[frame * channels + ch])
            .collect();

        let faster: Vec<f32> = resample_ratio(&channel, factor);
        let restored = resample_to_length(&faster, channel.len());

        if ch == 0 {
            samples.resize(restored.len() * channels, 0.0);
        }
        for (frame, &sample) in restored.iter().enumerate() {
            samples[frame * channels + ch] = sample;
        }
    }

    PcmAudio {
        samples,
        channels: audio.channels,
        sample_rate: audio.sample_rate,
    }
}
