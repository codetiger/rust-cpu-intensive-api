use serde::{Deserialize, Serialize};

/// Request payload for CPU-bound processing
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProcessRequest {
    /// The data payload to process
    pub payload: String,
}

/// Response from CPU-bound processing
#[derive(Debug, Clone, Serialize)]
pub struct ProcessResponse {
    /// The processed result
    pub result: String,
    /// Processing time in milliseconds
    pub processing_time_ms: f64,
}

/// Health check response
#[derive(Debug, Clone, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub cpu_cores: usize,
    pub rayon_threads: usize,
}

/// Error response
#[derive(Debug, Clone, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}