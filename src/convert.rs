use crate::error::{Result, SoundCoreError};
use crate::num::f32_to_i16;
use crate::resample::resample_pcm;
use crate::wav::PcmAudio;

pub const DISCORD_SAMPLE_RATE: u32 = 48_000;
pub const DISCORD_CHANNELS: u16 = 2;

pub fn to_stereo(audio: &PcmAudio) -> PcmAudio {
    if audio.channels == 2 {
        return audio.clone();
    }
    if audio.channels != 1 {
        return audio.clone();
    }

    let mut samples = Vec::with_capacity(audio.samples.len() * 2);
    for &sample in &audio.samples {
        samples.push(sample);
        samples.push(sample);
    }

    PcmAudio {
        samples,
        channels: 2,
        sample_rate: audio.sample_rate,
    }
}

pub fn to_mono(audio: &PcmAudio) -> PcmAudio {
    if audio.channels == 1 {
        return audio.clone();
    }
    if audio.channels != 2 {
        return audio.clone();
    }

    let frame_count = audio.frame_count();
    let mut samples = Vec::with_capacity(frame_count);
    for frame in 0..frame_count {
        let left = audio.samples[frame * 2];
        let right = audio.samples[frame * 2 + 1];
        samples.push((left + right) * 0.5);
    }

    PcmAudio {
        samples,
        channels: 1,
        sample_rate: audio.sample_rate,
    }
}

pub fn to_discord_pcm_bytes(input: &[u8]) -> Result<Vec<u8>> {
    let audio = crate::wav::decode_wav(input)?;
    let stereo = to_stereo(&audio);
    let resampled = resample_pcm(&stereo, DISCORD_SAMPLE_RATE);
    let bytes = pcm_to_s16be_interleaved(&resampled);
    if bytes.is_empty() {
        return Err(SoundCoreError::EmptyOutput);
    }
    Ok(bytes)
}

pub fn pcm_to_s16be_interleaved(audio: &PcmAudio) -> Vec<u8> {
    let mut out = Vec::with_capacity(audio.samples.len() * 2);
    for &sample in &audio.samples {
        let scaled = f32_to_i16(sample);
        let [hi, lo] = scaled.to_be_bytes();
        out.push(hi);
        out.push(lo);
    }
    out
}
