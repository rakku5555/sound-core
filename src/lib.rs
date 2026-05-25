#![deny(unsafe_code)]

mod convert;
mod error;
mod ffi;
mod num;
mod pitch;
mod resample;
mod wav;

pub use convert::{to_discord_pcm_bytes, DISCORD_CHANNELS, DISCORD_SAMPLE_RATE};
pub use error::{Result, SoundCoreError};
pub use ffi::{
    sound_core_buffer_free, sound_core_pitch_convert, sound_core_to_discord_pcm, sound_core_version,
    SoundCoreBuffer, SOUND_CORE_ERR_DECODE, SOUND_CORE_ERR_EMPTY, SOUND_CORE_ERR_ENCODE,
    SOUND_CORE_ERR_INVALID_INPUT, SOUND_CORE_ERR_NULL_PTR, SOUND_CORE_ERR_PANIC,
    SOUND_CORE_ERR_PITCH, SOUND_CORE_OK,
};
pub use pitch::{pitch_convert, PITCH_OUTPUT_SAMPLE_RATE};
pub use wav::{decode_wav, encode_wav_mono, PcmAudio};

#[cfg(test)]
mod tests {
    use super::*;

    fn make_wav(sample_rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
        use crate::num::usize_to_u32;

        let data_size = samples.len() * 2;
        let mut out = Vec::with_capacity(44 + data_size);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36u32 + usize_to_u32(data_size)).to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&sample_rate.to_le_bytes());
        out.extend_from_slice(&(sample_rate * u32::from(channels) * 2).to_le_bytes());
        out.extend_from_slice(&(channels * 2).to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&usize_to_u32(data_size).to_le_bytes());
        for &sample in samples {
            out.extend_from_slice(&sample.to_le_bytes());
        }
        out
    }

    #[test]
    fn decode_and_encode_wav_roundtrip() {
        let wav = make_wav(8000, 1, &[0, 1000, -1000, 2000]);
        let audio = decode_wav(&wav).expect("decode");
        assert_eq!(audio.channels, 1);
        assert_eq!(audio.sample_rate, 8000);
        assert_eq!(audio.frame_count(), 4);

        let encoded = encode_wav_mono(&audio, 8000).expect("encode");
        let decoded = decode_wav(&encoded).expect("re-decode");
        assert_eq!(decoded.frame_count(), 4);
    }

    #[test]
    fn to_discord_pcm_produces_s16be_stereo_48k() {
        let wav = make_wav(8000, 1, &[0; 8000]);
        let pcm = to_discord_pcm_bytes(&wav).expect("convert");
        assert!(!pcm.is_empty());
        assert_eq!(pcm.len() % 4, 0);
        let frames = pcm.len() / 4;
        assert_eq!(frames, 48_000);
    }

    #[test]
    fn pitch_convert_outputs_wav_8k_mono() {
        let wav = make_wav(8000, 1, &[1000, -1000, 500, -500]);
        let out = pitch_convert(&wav, 120).expect("pitch");
        let audio = decode_wav(&out).expect("decode pitched");
        assert_eq!(audio.sample_rate, 8000);
        assert_eq!(audio.channels, 1);
        assert_eq!(audio.frame_count(), 4);
    }

    #[test]
    fn pitch_100_is_unchanged_length() {
        let wav = make_wav(8000, 1, &[1000, -1000, 500, -500, 250]);
        let out = pitch_convert(&wav, 100).expect("pitch");
        let audio = decode_wav(&out).expect("decode");
        assert_eq!(audio.frame_count(), 5);
    }
}
