pub mod config;
pub mod handlers;
pub mod middleware;
pub mod models;
pub mod telemetry;

pub use handlers::RedisPool;

#[derive(Clone)]
pub struct AppState {
    pub db_pool: sqlx::PgPool,
    pub redis_pool: RedisPool,
}

// Re-export for use in handlers
pub type State = AppState;
