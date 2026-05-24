use std::ptr;

use super::buffer::SoundCoreBuffer;
use super::{SOUND_CORE_ERR_INVALID_INPUT, SOUND_CORE_ERR_NULL_PTR, SOUND_CORE_OK};

pub(crate) fn input_bytes<'a>(input: *const u8, input_len: usize) -> Result<&'a [u8], i32> {
    if input.is_null() || input_len == 0 {
        return Err(SOUND_CORE_ERR_INVALID_INPUT);
    }

    // SAFETY: The caller guarantees `input` points to `input_len` valid bytes for the call duration.
    Ok(unsafe { std::slice::from_raw_parts(input, input_len) })
}

pub(crate) fn write_output(output: *mut SoundCoreBuffer, bytes: Vec<u8>) -> i32 {
    if output.is_null() {
        return SOUND_CORE_ERR_NULL_PTR;
    }

    // SAFETY: The caller guarantees `output` points to writable storage for one `SoundCoreBuffer`.
    unsafe {
        ptr::write(output, SoundCoreBuffer::from_vec(bytes));
    }

    SOUND_CORE_OK
}
