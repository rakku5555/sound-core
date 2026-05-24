use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SoundCoreError {
    InvalidInput(&'static str),
    WavDecode(&'static str),
    WavEncode(&'static str),
    PitchOutOfRange,
    EmptyOutput,
}

impl fmt::Display for SoundCoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
            Self::WavDecode(msg) => write!(f, "wav decode error: {msg}"),
            Self::WavEncode(msg) => write!(f, "wav encode error: {msg}"),
            Self::PitchOutOfRange => write!(f, "pitch must be between 1 and 1000"),
            Self::EmptyOutput => write!(f, "conversion produced empty output"),
        }
    }
}

impl std::error::Error for SoundCoreError {}

pub type Result<T> = std::result::Result<T, SoundCoreError>;
