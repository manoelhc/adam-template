use axum::{extract::State, http::StatusCode, Json};
use redis::AsyncCommands;

use crate::models::CacheEntry;

#[allow(dead_code)] // Exported for use in library users
pub type RedisPool = redis::aio::ConnectionManager;

/// Set a value in Redis cache
#[utoipa::path(
    post,
    path = "/api/cache",
    request_body = CacheEntry,
    responses(
        (status = 200, description = "Value cached successfully", body = CacheEntry),
        (status = 500, description = "Internal server error")
    ),
    tag = "Cache"
)]
pub async fn set_cache(
    State(state): State<crate::AppState>,
    Json(payload): Json<CacheEntry>,
) -> Result<Json<CacheEntry>, StatusCode> {
    let mut redis_client = state.redis_pool.clone();
    redis_client
        .set::<_, _, ()>(&payload.key, &payload.value)
        .await
        .map_err(|e| {
            tracing::error!("Failed to set cache: {:?}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(payload))
}

/// Get a value from Redis cache
#[utoipa::path(
    get,
    path = "/api/cache/{key}",
    responses(
        (status = 200, description = "Value retrieved successfully", body = CacheEntry),
        (status = 404, description = "Key not found"),
        (status = 500, description = "Internal server error")
    ),
    params(
        ("key" = String, Path, description = "Cache key")
    ),
    tag = "Cache"
)]
pub async fn get_cache(
    State(state): State<crate::AppState>,
    axum::extract::Path(key): axum::extract::Path<String>,
) -> Result<Json<CacheEntry>, StatusCode> {
    let mut redis_client = state.redis_pool.clone();
    let value: Option<String> = redis_client.get(&key).await.map_err(|e| {
        tracing::error!("Failed to get cache: {:?}", e);
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    match value {
        Some(v) => Ok(Json(CacheEntry { key, value: v })),
        None => Err(StatusCode::NOT_FOUND),
    }
}

#[cfg(test)]
mod tests {
    // Tests would go here when Redis is available
}
