use crate::{models::*, processor, AppState};
use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};

/// Health check endpoint
pub async fn health_check(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        cpu_cores: num_cpus::get(),
        rayon_threads: state.rayon_pool.current_num_threads(),
    })
}

/// Main processing endpoint - demonstrates the key architecture pattern
pub async fn process_handler(
    State(state): State<AppState>,
    Json(request): Json<ProcessRequest>,
) -> Result<Json<ProcessResponse>, AppError> {
    let pool = state.rayon_pool.clone();
    let pool_clone = pool.clone();
    
    // Bridge async Tokio with sync Rayon using oneshot channel
    let (tx, rx) = tokio::sync::oneshot::channel();
    
    pool.spawn(move || {
        let response = processor::process_request(request, pool_clone);
        let _ = tx.send(response);
    });
    
    let response = rx.await
        .map_err(|e| AppError(format!("Channel error: {}", e)))?;
    
    Ok(Json(response))
}

#[derive(Debug)]
pub struct AppError(String);

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse { error: self.0 }))
            .into_response()
    }
}