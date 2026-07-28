use serde::Serialize;

/// Flat, JSON-serializable error returned to the frontend from Tauri commands.
#[derive(Debug, Serialize)]
pub struct AppError(String);

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        AppError(err.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        AppError(err.to_string())
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub type AppResult<T> = Result<T, AppError>;
