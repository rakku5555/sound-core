use std::convert::TryFrom;

use sound_core::{
    sound_core_buffer_free, sound_core_to_discord_pcm, SoundCoreBuffer, SOUND_CORE_OK,
};

fn make_wav(sample_rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
    let data_size = samples.len() * 2;
    let data_size_u32 = u32::try_from(data_size).expect("test wav data too large");
    let mut out = Vec::with_capacity(44 + data_size);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36u32 + data_size_u32).to_le_bytes());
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
    out.extend_from_slice(&data_size_u32.to_le_bytes());
    for &sample in samples {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

#[test]
fn c_api_to_discord_pcm_and_free() {
    let wav = make_wav(8000, 1, &[0; 4000]);
    let mut output = SoundCoreBuffer {
        data: std::ptr::null_mut(),
        len: 0,
    };

    let code = sound_core_to_discord_pcm(wav.as_ptr(), wav.len(), &mut output);
    assert_eq!(code, SOUND_CORE_OK);
    assert!(!output.data.is_null());
    assert!(output.len > 0);

    sound_core_buffer_free(&mut output);
}
