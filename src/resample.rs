use crate::num::{f32_floor_to_usize, f64_round_to_usize, usize_to_f64, usize_to_u32, u32_to_f32};

pub fn resample_ratio(input: &[f32], ratio: f64) -> Vec<f32> {
    if input.is_empty() || ratio <= 0.0 {
        return Vec::new();
    }
    if (ratio - 1.0).abs() < f64::EPSILON {
        return input.to_vec();
    }

    let output_len = f64_round_to_usize(usize_to_f64(input.len()) / ratio);
    resample_to_length(input, output_len)
}

pub fn resample_to_length(input: &[f32], target_len: usize) -> Vec<f32> {
    if target_len == 0 {
        return Vec::new();
    }
    if input.is_empty() {
        return vec![0.0; target_len];
    }
    if input.len() == 1 {
        return vec![input[0]; target_len];
    }
    if input.len() == target_len {
        return input.to_vec();
    }

    let mut output = Vec::with_capacity(target_len);
    let max_index = u32_to_f32(usize_to_u32(input.len().saturating_sub(1)));

    for i in 0..target_len {
        let position = if target_len == 1 {
            0.0f32
        } else {
            u32_to_f32(usize_to_u32(i)) * max_index / u32_to_f32(usize_to_u32(target_len - 1))
        };

        let index = f32_floor_to_usize(position);
        let fraction = position - u32_to_f32(usize_to_u32(index));
        let sample = if index + 1 < input.len() {
            input[index] * (1.0 - fraction) + input[index + 1] * fraction
        } else {
            input[index]
        };
        output.push(sample);
    }

    output
}

pub fn resample_pcm(audio: &crate::wav::PcmAudio, target_rate: u32) -> crate::wav::PcmAudio {
    if audio.sample_rate == target_rate || audio.frame_count() == 0 {
        return audio.clone();
    }

    let channels = usize::from(audio.channels);
    let ratio = f64::from(audio.sample_rate) / f64::from(target_rate);
    let target_frames = f64_round_to_usize(usize_to_f64(audio.frame_count()) / ratio);
    let mut samples = Vec::with_capacity(target_frames * channels);

    for ch in 0..channels {
        let channel: Vec<f32> = (0..audio.frame_count())
            .map(|frame| audio.samples[frame * channels + ch])
            .collect();
        let resampled = resample_ratio(&channel, ratio);
        if ch == 0 {
            samples.resize(resampled.len() * channels, 0.0);
        }
        for (frame, &sample) in resampled.iter().enumerate() {
            samples[frame * channels + ch] = sample;
        }
    }

    crate::wav::PcmAudio {
        samples,
        channels: audio.channels,
        sample_rate: target_rate,
    }
}
