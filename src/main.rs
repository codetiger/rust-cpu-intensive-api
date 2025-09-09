use axum::{routing::{get, post}, Router};
use std::{net::SocketAddr, sync::Arc};

mod handlers;
mod models;
mod processor;

#[derive(Clone)]
pub struct AppState {
    pub rayon_pool: Arc<rayon::ThreadPool>,
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> anyhow::Result<()> {
    // Minimal Tokio threads for I/O, CPU work handled by Rayon
    let cpu_cores = std::env::var("CPU_CORES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(num_cpus::get);

    println!("CPU-bound API: {} CPU cores, 2 Tokio threads", cpu_cores);

    // Rayon thread pool for CPU-bound work
    let rayon_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(cpu_cores)
        .build()?;

    let app_state = AppState {
        rayon_pool: Arc::new(rayon_pool),
    };

    let app = Router::new()
        .route("/health", get(handlers::health_check))
        .route("/process", post(handlers::process_handler))
        .with_state(app_state);

    let port = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    println!("Server listening on {}", addr);
    
    axum::serve(listener, app)
        .tcp_nodelay(true)
        .await?;

    Ok(())
}