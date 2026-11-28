//! Use cases shared by Tauri commands and Axum routes.

use starter_contracts::HealthResponse;

pub mod notes;

pub fn health() -> HealthResponse {
    HealthResponse {
        status: "ok".to_owned(),
        platform: starter_platform::current_operating_system().to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::health;

    #[test]
    fn health_reports_ok_and_a_platform() {
        let result = health();
        assert_eq!(result.status, "ok");
        assert!(!result.platform.is_empty());
    }
}
