pub fn resample_ratio(input: &[f32], ratio: f64) -> Vec<f32> {
    if input.is_empty() || ratio <= 0.0 {
        return Vec::new();
    }
    if (ratio - 1.0).abs() < f64::EPSILON {
        return input.to_vec();
    }

    let output_len = ((input.len() as f64) / ratio).round().max(1.0) as usize;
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
    let max_index = (input.len() - 1) as f64;

    for i in 0..target_len {
        let position = if target_len == 1 {
            0.0
        } else {
            (i as f64) * max_index / (target_len - 1) as f64
        };

        let index = position.floor() as usize;
        let fraction = position - index as f64;
        let sample = if index + 1 < input.len() {
            input[index] * (1.0 - fraction) as f32 + input[index + 1] * fraction as f32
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

    let channels = audio.channels as usize;
    let ratio = audio.sample_rate as f64 / target_rate as f64;
    let target_frames = ((audio.frame_count() as f64) / ratio).round().max(1.0) as usize;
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
