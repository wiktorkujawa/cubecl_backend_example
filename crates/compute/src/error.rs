use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ComputeError {
    EmptyInput,
    InvalidGrid,
    LaunchExceedsLimits,
    NoDevice,
    UnknownDevice(String),
    ReadFailed(String),
}

impl fmt::Display for ComputeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // General errors
            Self::NoDevice => write!(f, "no compute device is available in this build"),
            Self::UnknownDevice(id) => write!(f, "unknown device: {id}"),
            Self::ReadFailed(reason) => write!(f, "failed to read device output: {reason}"),
            // Operation errors
            Self::EmptyInput => write!(f, "input must contain at least one value"),
            Self::InvalidGrid => {
                write!(f, "grid must be at least 3x3 and match width * height")
            }
            Self::LaunchExceedsLimits => {
                write!(f, "launch does not fit in the selected device limits")
            }
        }
    }
}

impl std::error::Error for ComputeError {}
