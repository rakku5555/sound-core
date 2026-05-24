/// Output buffer allocated by sound-core. Must be freed with `sound_core_buffer_free`.
#[repr(C)]
pub struct SoundCoreBuffer {
    pub data: *mut u8,
    pub len: usize,
}

impl SoundCoreBuffer {
    pub(crate) fn from_vec(bytes: Vec<u8>) -> Self {
        let mut boxed = bytes.into_boxed_slice();
        let buffer = Self {
            data: boxed.as_mut_ptr(),
            len: boxed.len(),
        };
        std::mem::forget(boxed);
        buffer
    }

    pub(crate) fn free_at(buffer: *mut Self) {
        if buffer.is_null() {
            return;
        }

        // SAFETY: `buffer` must point to a `SoundCoreBuffer` written by this library.
        let buf = unsafe { buffer.read() };
        if buf.data.is_null() || buf.len == 0 {
            return;
        }

        // SAFETY: `data` and `len` were produced by `from_vec`.
        unsafe {
            drop(Vec::from_raw_parts(buf.data, buf.len, buf.len));
        }
    }
}
