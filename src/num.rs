use std::convert::TryFrom;

/// Converts `usize` to `u32` (e.g. WAV header fields).
pub fn usize_to_u32(value: usize) -> u32 {
    u32::try_from(value).expect("value exceeds u32::MAX")
}

/// Converts `usize` to `f64` via `u32`.
pub fn usize_to_f64(value: usize) -> f64 {
    f64::from(usize_to_u32(value))
}

/// Converts `u32` to `usize`.
pub fn u32_to_usize(value: u32) -> usize {
    usize::try_from(value).expect("u32 does not fit in usize")
}

/// Converts `u32` to `f32` via `f64`.
pub fn u32_to_f32(value: u32) -> f32 {
    f64_to_f32(f64::from(value))
}

/// Converts `f64` to `f32` (on this toolchain: `f64` → string → `f32`).
pub fn f64_to_f32(value: f64) -> f32 {
    if value == 0.0 {
        return 0.0;
    }
    if value.is_nan() {
        return f32::NAN;
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            f32::NEG_INFINITY
        } else {
            f32::INFINITY
        };
    }
    value
        .to_string()
        .parse()
        .unwrap_or(if value.is_sign_negative() {
            f32::MIN
        } else {
            f32::MAX
        })
}

/// Converts `i32` to `f32` via `f64`.
pub fn i32_to_f32(value: i32) -> f32 {
    f64_to_f32(f64::from(value))
}

/// Floors a non-negative `f64` to `u32` (inverse of `f64::from(u32)`).
fn f64_floor_to_u32_positive(value: f64) -> u32 {
    debug_assert!(value.is_finite() && value >= 0.0);
    if value >= f64::from(u32::MAX) {
        return u32::MAX;
    }
    let mut lo = 0u32;
    let mut hi = u32::MAX;
    while lo < hi {
        let mid = ((u64::from(lo) + u64::from(hi) + 1) / 2) as u32;
        if f64::from(mid) <= value {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}

/// Floors a non-negative `f32` to `u32`.
fn f32_floor_to_u32_positive(value: f32) -> u32 {
    debug_assert!(value.is_finite() && value >= 0.0);
    if value >= u32_to_f32(u32::MAX) {
        return u32::MAX;
    }
    let mut lo = 0u32;
    let mut hi = u32::MAX;
    while lo < hi {
        let mid = ((u64::from(lo) + u64::from(hi) + 1) / 2) as u32;
        if u32_to_f32(mid) <= value {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}


/// Rounds `f64` to a positive `usize` (e.g. resampled frame count).
pub fn f64_round_to_usize(value: f64) -> usize {
    u32_to_usize(f64_floor_to_u32_positive(value.round().max(1.0)))
}

/// Floors `f32` to `usize`.
pub fn f32_floor_to_usize(value: f32) -> usize {
    u32_to_usize(f32_floor_to_u32_positive(value.max(0.0)))
}

/// Converts a normalized `f32` sample in [-1, 1] to `i16` PCM.
pub fn f32_to_i16(sample: f32) -> i16 {
    let scaled = (sample.clamp(-1.0, 1.0) * 32767.0).round();
    if scaled >= 0.0 {
        i16::try_from(i32::try_from(f32_floor_to_u32_positive(scaled)).unwrap_or(i32::MAX))
            .unwrap_or(i16::MAX)
    } else {
        -i16::try_from(i32::try_from(f32_floor_to_u32_positive(-scaled)).unwrap_or(i32::MAX))
            .unwrap_or(i16::MAX)
    }
}
