use adam_template::handlers::health::health_check;

#[tokio::test]
async fn test_health_endpoint_returns_ok() {
    let result = health_check().await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_health_endpoint_returns_healthy_status() {
    let result = health_check().await;
    let response = result.unwrap().0;
    assert_eq!(response.status, "healthy");
}

#[tokio::test]
async fn test_health_endpoint_returns_timestamp() {
    let result = health_check().await;
    let response = result.unwrap().0;
    assert!(response.timestamp > 0);
}
