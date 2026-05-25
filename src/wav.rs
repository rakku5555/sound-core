use std::convert::TryFrom;

use crate::error::{Result, SoundCoreError};
use crate::num::{f32_to_i16, i32_to_f32, usize_to_u32};

const RIFF: &[u8; 4] = b"RIFF";
const WAVE: &[u8; 4] = b"WAVE";
const FMT: &[u8; 4] = b"fmt ";
const DATA: &[u8; 4] = b"data";

fn fixed_bytes<const N: usize>(bytes: &[u8], msg: &'static str) -> Result<[u8; N]> {
    bytes.try_into().map_err(|_| SoundCoreError::WavDecode(msg))
}

fn read_u32_le(bytes: &[u8], msg: &'static str) -> Result<u32> {
    Ok(u32::from_le_bytes(fixed_bytes(bytes, msg)?))
}

fn read_u16_le(bytes: &[u8], msg: &'static str) -> Result<u16> {
    Ok(u16::from_le_bytes(fixed_bytes(bytes, msg)?))
}

fn read_i16_le(bytes: &[u8], msg: &'static str) -> Result<i16> {
    Ok(i16::from_le_bytes(fixed_bytes(bytes, msg)?))
}

fn read_i32_le(bytes: &[u8], msg: &'static str) -> Result<i32> {
    Ok(i32::from_le_bytes(fixed_bytes(bytes, msg)?))
}

#[derive(Debug, Clone)]
pub struct PcmAudio {
    pub samples: Vec<f32>,
    pub channels: u16,
    pub sample_rate: u32,
}

impl PcmAudio {
    pub fn frame_count(&self) -> usize {
        if self.channels == 0 {
            return 0;
        }
        self.samples.len() / usize::from(self.channels)
    }
}

pub fn decode_wav(input: &[u8]) -> Result<PcmAudio> {
    if input.len() < 44 {
        return Err(SoundCoreError::WavDecode("input too short"));
    }
    if &input[0..4] != RIFF || &input[8..12] != WAVE {
        return Err(SoundCoreError::WavDecode("not a RIFF/WAVE file"));
    }

    let mut pos = 12usize;
    let mut audio_format = 0u16;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut bits_per_sample = 0u16;
    let mut data_offset = None::<usize>;
    let mut data_size = 0usize;

    while pos + 8 <= input.len() {
        let chunk_id = &input[pos..pos + 4];
        let chunk_size = usize::try_from(read_u32_le(
            &input[pos + 4..pos + 8],
            "truncated chunk header",
        )?)
        .map_err(|_| SoundCoreError::WavDecode("chunk size too large"))?;
        let chunk_start = pos + 8;
        if chunk_start + chunk_size > input.len() {
            return Err(SoundCoreError::WavDecode("chunk extends past end of file"));
        }

        if chunk_id == FMT {
            if chunk_size < 16 {
                return Err(SoundCoreError::WavDecode("fmt chunk too small"));
            }
            audio_format = read_u16_le(&input[chunk_start..chunk_start + 2], "truncated fmt chunk")?;
            channels = read_u16_le(&input[chunk_start + 2..chunk_start + 4], "truncated fmt chunk")?;
            sample_rate = read_u32_le(&input[chunk_start + 4..chunk_start + 8], "truncated fmt chunk")?;
            bits_per_sample =
                read_u16_le(&input[chunk_start + 14..chunk_start + 16], "truncated fmt chunk")?;
        } else if chunk_id == DATA {
            data_offset = Some(chunk_start);
            data_size = chunk_size;
        }

        pos = chunk_start + chunk_size + (chunk_size % 2);
    }

    let data_offset = data_offset.ok_or(SoundCoreError::WavDecode("missing data chunk"))?;
    if channels == 0 || sample_rate == 0 {
        return Err(SoundCoreError::WavDecode("missing or invalid fmt chunk"));
    }
    if audio_format != 1 {
        return Err(SoundCoreError::WavDecode("only PCM WAV is supported"));
    }

    let bytes_per_sample = usize::from(bits_per_sample / 8);
    if bytes_per_sample == 0 || bits_per_sample % 8 != 0 {
        return Err(SoundCoreError::WavDecode("unsupported bits per sample"));
    }

    let channel_count = usize::from(channels);
    let frame_size = bytes_per_sample * channel_count;
    if frame_size == 0 || data_size % frame_size != 0 {
        return Err(SoundCoreError::WavDecode("invalid data chunk size"));
    }

    let frame_count = data_size / frame_size;
    let mut samples = Vec::with_capacity(frame_count * channel_count);
    let data = &input[data_offset..data_offset + data_size];

    for frame in 0..frame_count {
        for ch in 0..channel_count {
            let offset = frame * frame_size + ch * bytes_per_sample;
            let value = match bits_per_sample {
                8 => {
                    let sample = i32::from(data[offset]) - 128;
                    i32_to_f32(sample) / 128.0
                }
                16 => {
                    let sample = read_i16_le(&data[offset..offset + 2], "truncated sample data")?;
                    f32::from(sample) / 32768.0
                }
                24 => {
                    let b0 = i32::from(data[offset]);
                    let b1 = i32::from(data[offset + 1]);
                    let b2 = i32::from(data[offset + 2]);
                    let sample = (b0 | (b1 << 8) | (b2 << 16)) << 8 >> 8;
                    i32_to_f32(sample) / 8388608.0
                }
                32 => {
                    let sample = read_i32_le(&data[offset..offset + 4], "truncated sample data")?;
                    i32_to_f32(sample) / 2147483648.0
                }
                _ => return Err(SoundCoreError::WavDecode("unsupported bits per sample")),
            };
            samples.push(value.clamp(-1.0, 1.0));
        }
    }

    Ok(PcmAudio {
        samples,
        channels,
        sample_rate,
    })
}

pub fn encode_wav_mono(audio: &PcmAudio, sample_rate: u32) -> Result<Vec<u8>> {
    if audio.channels != 1 {
        return Err(SoundCoreError::WavEncode("expected mono audio"));
    }

    let data_size = audio.samples.len() * 2;
    let mut out = Vec::with_capacity(44 + data_size);

    out.extend_from_slice(RIFF);
    out.extend_from_slice(&(36u32 + usize_to_u32(data_size)).to_le_bytes());
    out.extend_from_slice(WAVE);
    out.extend_from_slice(FMT);
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(DATA);
    out.extend_from_slice(&usize_to_u32(data_size).to_le_bytes());

    for &sample in &audio.samples {
        let scaled = f32_to_i16(sample);
        out.extend_from_slice(&scaled.to_le_bytes());
    }

    Ok(out)
}
