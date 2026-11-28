//! Narrow, testable OS abstraction points. Add native APIs behind this crate.

use starter_domain::OperatingSystem;

pub fn operating_system() -> OperatingSystem {
    #[cfg(target_os = "macos")]
    {
        OperatingSystem::Macos
    }
    #[cfg(target_os = "windows")]
    {
        OperatingSystem::Windows
    }
    #[cfg(target_os = "linux")]
    {
        OperatingSystem::Linux
    }
    #[cfg(target_os = "android")]
    {
        OperatingSystem::Android
    }
    #[cfg(target_os = "ios")]
    {
        OperatingSystem::Ios
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "windows",
        target_os = "linux",
        target_os = "android",
        target_os = "ios"
    )))]
    {
        OperatingSystem::Unknown
    }
}

pub fn current_operating_system() -> &'static str {
    match operating_system() {
        OperatingSystem::Macos => "macos",
        OperatingSystem::Windows => "windows",
        OperatingSystem::Linux => "linux",
        OperatingSystem::Android => "android",
        OperatingSystem::Ios => "ios",
        OperatingSystem::Unknown => "unknown",
    }
}
