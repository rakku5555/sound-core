//! C ABI for JNA. Pointer handling is confined to this module.

#![allow(unsafe_code)]

mod buffer;
mod pointer;

use std::panic::{catch_unwind, AssertUnwindSafe};

use crate::convert::to_discord_pcm_bytes;
use crate::pitch::pitch_convert;

pub use buffer::SoundCoreBuffer;

pub const SOUND_CORE_OK: i32 = 0;
pub const SOUND_CORE_ERR_INVALID_INPUT: i32 = -1;
pub const SOUND_CORE_ERR_DECODE: i32 = -2;
pub const SOUND_CORE_ERR_ENCODE: i32 = -3;
pub const SOUND_CORE_ERR_PITCH: i32 = -4;
pub const SOUND_CORE_ERR_NULL_PTR: i32 = -5;
pub const SOUND_CORE_ERR_EMPTY: i32 = -6;
pub const SOUND_CORE_ERR_PANIC: i32 = -99;

fn map_error(err: crate::error::SoundCoreError) -> i32 {
    match err {
        crate::error::SoundCoreError::InvalidInput(_) => SOUND_CORE_ERR_INVALID_INPUT,
        crate::error::SoundCoreError::WavDecode(_) => SOUND_CORE_ERR_DECODE,
        crate::error::SoundCoreError::WavEncode(_) => SOUND_CORE_ERR_ENCODE,
        crate::error::SoundCoreError::PitchOutOfRange => SOUND_CORE_ERR_PITCH,
        crate::error::SoundCoreError::EmptyOutput => SOUND_CORE_ERR_EMPTY,
    }
}

fn run<F>(f: F) -> i32
where
    F: FnOnce() -> i32,
{
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(code) => code,
        Err(_) => SOUND_CORE_ERR_PANIC,
    }
}

/// Convert WAV (or PCM-in-WAV) bytes to Discord raw PCM: s16be, 48kHz, stereo.
#[unsafe(no_mangle)]
pub extern "C" fn sound_core_to_discord_pcm(
    input: *const u8,
    input_len: usize,
    output: *mut SoundCoreBuffer,
) -> i32 {
    run(|| {
        let input_slice = match pointer::input_bytes(input, input_len) {
            Ok(slice) => slice,
            Err(code) => return code,
        };

        match to_discord_pcm_bytes(input_slice) {
            Ok(bytes) => pointer::write_output(output, bytes),
            Err(err) => map_error(err),
        }
    })
}

/// Apply pitch conversion while preserving duration, then output 8kHz mono WAV.
///
/// `pitch` is expressed as a percentage where 100 means no change.
#[unsafe(no_mangle)]
pub extern "C" fn sound_core_pitch_convert(
    input: *const u8,
    input_len: usize,
    pitch: i32,
    output: *mut SoundCoreBuffer,
) -> i32 {
    run(|| {
        let input_slice = match pointer::input_bytes(input, input_len) {
            Ok(slice) => slice,
            Err(code) => return code,
        };

        match pitch_convert(input_slice, pitch) {
            Ok(bytes) => pointer::write_output(output, bytes),
            Err(err) => map_error(err),
        }
    })
}

/// Free a buffer returned by sound-core functions.
#[unsafe(no_mangle)]
pub extern "C" fn sound_core_buffer_free(buffer: *mut SoundCoreBuffer) {
    SoundCoreBuffer::free_at(buffer);
}

/// Returns a static library version string.
#[unsafe(no_mangle)]
pub extern "C" fn sound_core_version() -> *const std::os::raw::c_char {
    static VERSION: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();
    VERSION.as_ptr().cast()
}
