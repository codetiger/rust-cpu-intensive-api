use crate::models::{ProcessRequest, ProcessResponse};
use std::sync::Arc;
use std::time::Instant;

/// Process a request using the Rayon thread pool
/// This bridges the async HTTP layer with CPU-bound computation
pub fn process_request(
    request: ProcessRequest,
    pool: Arc<rayon::ThreadPool>,
) -> ProcessResponse {
    let start = Instant::now();
    
    // Execute CPU-bound work in the Rayon thread pool
    let result = pool.install(|| {
        cpu_bound_computation(&request.payload)
    });
    
    ProcessResponse {
        result,
        processing_time_ms: start.elapsed().as_secs_f64() * 1000.0,
    }
}

/// CPU-bound computation example
/// Replace with your actual CPU-intensive business logic
fn cpu_bound_computation(payload: &str) -> String {
    let mut hash = fnv1a_hash(payload.as_bytes());
    
    // Simulate CPU-intensive work (calibrated for ~2-5ms)
    const ITERATIONS: usize = 50_000;
    for i in 0..ITERATIONS {
        hash = mix_hash(hash, i);
    }
    
    format!("processed_{:016x}", hash)
}

#[inline(always)]
fn fnv1a_hash(bytes: &[u8]) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;
    
    let mut hash = FNV_OFFSET;
    for &byte in bytes {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

#[inline(always)]
fn mix_hash(mut state: u64, iteration: usize) -> u64 {
    const PRIME1: u64 = 0x9E3779B97F4A7C15;
    const PRIME2: u64 = 0xBF58476D1CE4E5B9;
    
    state ^= iteration as u64;
    state = state.wrapping_mul(PRIME1);
    state ^= state >> 33;
    state = state.wrapping_mul(PRIME2);
    state ^= state >> 29;
    
    // Additional mixing for CPU intensity
    for _ in 0..10 {
        state = state.wrapping_mul(state | 1);
        state ^= state >> 32;
    }
    
    state
}