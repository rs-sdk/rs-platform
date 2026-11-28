//! Platform-independent domain types.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatingSystem {
    Macos,
    Windows,
    Linux,
    Android,
    Ios,
    Unknown,
}
