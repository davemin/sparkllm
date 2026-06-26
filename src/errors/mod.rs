use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Serialize)]
pub struct ErrorBody {
    pub error: ErrorEnvelope,
}

#[derive(Debug, Clone, Serialize)]
pub struct ErrorEnvelope {
    pub code: &'static str,
    pub message: String,
}

#[derive(Debug, Error)]
pub enum SparkError {
    #[error("model not found: {0}")]
    ModelNotFound(String),
    #[error("backend not found: {0}")]
    BackendNotFound(String),
    #[error("backend crashed: {0}")]
    BackendCrashed(String),
    #[error("out of memory risk: {0}")]
    OutOfMemoryRisk(String),
    #[error("context too large: {0}")]
    ContextTooLarge(String),
    #[error("unsupported architecture: {0}")]
    UnsupportedArchitecture(String),
    #[error("unsupported model architecture: {0}")]
    UnsupportedModelArchitecture(String),
    #[error("quantization not available: {0}")]
    QuantizationNotAvailable(String),
    #[error("hugging face authentication required: {0}")]
    HfAuthRequired(String),
    #[error("unauthorized")]
    Unauthorized,
    #[error("rate limit exceeded")]
    RateLimited,
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("io error: {0}")]
    Io(String),
    #[error("configuration error: {0}")]
    Config(String),
    #[error("internal error: {0}")]
    Internal(String),
}

pub type Result<T> = std::result::Result<T, SparkError>;

impl SparkError {
    pub fn code(&self) -> &'static str {
        match self {
            SparkError::ModelNotFound(_) => "MODEL_NOT_FOUND",
            SparkError::BackendNotFound(_) => "BACKEND_NOT_FOUND",
            SparkError::BackendCrashed(_) => "BACKEND_CRASHED",
            SparkError::OutOfMemoryRisk(_) => "OUT_OF_MEMORY_RISK",
            SparkError::ContextTooLarge(_) => "CONTEXT_TOO_LARGE",
            SparkError::UnsupportedArchitecture(_) => "UNSUPPORTED_ARCHITECTURE",
            SparkError::UnsupportedModelArchitecture(_) => "UNSUPPORTED_MODEL_ARCHITECTURE",
            SparkError::QuantizationNotAvailable(_) => "QUANTIZATION_NOT_AVAILABLE",
            SparkError::HfAuthRequired(_) => "HF_AUTH_REQUIRED",
            SparkError::Unauthorized => "UNAUTHORIZED",
            SparkError::RateLimited => "RATE_LIMITED",
            SparkError::InvalidRequest(_) => "INVALID_REQUEST",
            SparkError::Io(_) => "IO_ERROR",
            SparkError::Config(_) => "CONFIG_ERROR",
            SparkError::Internal(_) => "INTERNAL_ERROR",
        }
    }

    pub fn status(&self) -> StatusCode {
        match self {
            SparkError::ModelNotFound(_) => StatusCode::NOT_FOUND,
            SparkError::BackendNotFound(_) => StatusCode::SERVICE_UNAVAILABLE,
            SparkError::BackendCrashed(_) => StatusCode::BAD_GATEWAY,
            SparkError::OutOfMemoryRisk(_) => StatusCode::INSUFFICIENT_STORAGE,
            SparkError::ContextTooLarge(_) => StatusCode::BAD_REQUEST,
            SparkError::UnsupportedArchitecture(_) => StatusCode::BAD_REQUEST,
            SparkError::UnsupportedModelArchitecture(_) => StatusCode::BAD_REQUEST,
            SparkError::QuantizationNotAvailable(_) => StatusCode::BAD_REQUEST,
            SparkError::HfAuthRequired(_) => StatusCode::UNAUTHORIZED,
            SparkError::Unauthorized => StatusCode::UNAUTHORIZED,
            SparkError::RateLimited => StatusCode::TOO_MANY_REQUESTS,
            SparkError::InvalidRequest(_) => StatusCode::BAD_REQUEST,
            SparkError::Io(_) => StatusCode::INTERNAL_SERVER_ERROR,
            SparkError::Config(_) => StatusCode::INTERNAL_SERVER_ERROR,
            SparkError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for SparkError {
    fn into_response(self) -> axum::response::Response {
        let status = self.status();
        let body = ErrorBody {
            error: ErrorEnvelope {
                code: self.code(),
                message: self.to_string(),
            },
        };
        (status, Json(body)).into_response()
    }
}

impl From<std::io::Error> for SparkError {
    fn from(value: std::io::Error) -> Self {
        SparkError::Io(value.to_string())
    }
}

impl From<toml::de::Error> for SparkError {
    fn from(value: toml::de::Error) -> Self {
        SparkError::Config(value.to_string())
    }
}

impl From<serde_json::Error> for SparkError {
    fn from(value: serde_json::Error) -> Self {
        SparkError::Internal(value.to_string())
    }
}
