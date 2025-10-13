mod config;
mod handlers;
mod middleware;
mod models;
mod telemetry;

use adam_template::AppState;
use axum::{
    routing::{get, post},
    Router,
};
use sqlx::postgres::PgPoolOptions;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    config::Config,
    handlers::{create_user, get_cache, get_users, health_check, set_cache},
    models::{CacheEntry, CreateUserRequest, ErrorResponse, HealthResponse, User},
};

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::health::health_check,
        handlers::postgres::get_users,
        handlers::postgres::create_user,
        handlers::redis::set_cache,
        handlers::redis::get_cache,
    ),
    components(
        schemas(HealthResponse, User, CreateUserRequest, CacheEntry, ErrorResponse)
    ),
    tags(
        (name = "Health", description = "Health check endpoints"),
        (name = "Users", description = "User management endpoints"),
        (name = "Cache", description = "Redis cache endpoints")
    ),
    info(
        title = "Adam Template API",
        version = "0.1.0",
        description = "REST API template with Rust, Axum, SQLx, Redis, and PostgreSQL"
    )
)]
struct ApiDoc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load environment variables
    dotenvy::dotenv().ok();

    // Initialize telemetry
    telemetry::init_telemetry("adam-template")?;

    // Load configuration
    let config = Config::from_env()?;

    // Initialize database pool
    let db_pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await?;

    // Run migrations
    sqlx::migrate!("./migrations").run(&db_pool).await?;

    tracing::info!("Database migrations completed");

    // Initialize Redis connection
    let redis_client = redis::Client::open(config.redis_url.as_str())?;
    let redis_pool = redis::aio::ConnectionManager::new(redis_client).await?;

    tracing::info!("Redis connection established");

    // Create app state
    let app_state = AppState {
        db_pool: db_pool.clone(),
        redis_pool: redis_pool.clone(),
    };

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build our application with routes
    let app = Router::new()
        // Health check endpoint
        .route("/health", get(health_check))
        // PostgreSQL endpoints
        .route("/api/users", get(get_users).post(create_user))
        // Redis endpoints
        .route("/api/cache", post(set_cache))
        .route("/api/cache/:key", get(get_cache))
        // Protected route example (uncomment to use)
        // .route("/api/protected", get(protected_handler))
        //     .layer(axum::middleware::from_fn(middleware::jwt_auth))
        // Add state
        .with_state(app_state)
        // Add Swagger UI
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        // Add middleware
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let addr = format!("{}:{}", config.server_host, config.server_port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    tracing::info!("Server starting on {}", addr);
    tracing::info!("Swagger UI available at http://{}/swagger-ui", addr);

    axum::serve(listener, app).await?;

    telemetry::shutdown_telemetry();

    Ok(())
}
