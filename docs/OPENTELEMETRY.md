# OpenTelemetry Setup Guide

This guide explains how to configure and use OpenTelemetry for observability in adam-template.

## Overview

The template includes OpenTelemetry integration for:
- **Distributed Tracing**: Track requests across services
- **Metrics**: Monitor application performance
- **Logging**: Structured JSON logs with trace correlation

## Default Configuration

By default, the application logs traces in JSON format to stdout. This is useful for:
- Development environments
- Container logs (Docker, Kubernetes)
- Log aggregation systems (ELK, Splunk, etc.)

## Exporting to OpenTelemetry Collector

To send telemetry data to an OTLP collector:

### 1. Set Environment Variable

```bash
export OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
```

Or add to `.env`:
```
OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
```

### 2. Run OpenTelemetry Collector

Using Docker:

```bash
docker run -p 4317:4317 -p 4318:4318 \
  -v $(pwd)/otel-collector-config.yaml:/etc/otel-collector-config.yaml \
  otel/opentelemetry-collector:latest \
  --config=/etc/otel-collector-config.yaml
```

Example `otel-collector-config.yaml`:

```yaml
receivers:
  otlp:
    protocols:
      grpc:
        endpoint: 0.0.0.0:4317
      http:
        endpoint: 0.0.0.0:4318

processors:
  batch:

exporters:
  logging:
    loglevel: debug
  # Add other exporters (Jaeger, Prometheus, etc.)

service:
  pipelines:
    traces:
      receivers: [otlp]
      processors: [batch]
      exporters: [logging]
    metrics:
      receivers: [otlp]
      processors: [batch]
      exporters: [logging]
```

## Integration with Observability Platforms

### Jaeger (Distributed Tracing)

1. Run Jaeger:

```bash
docker run -d --name jaeger \
  -p 16686:16686 \
  -p 4317:4317 \
  jaegertracing/all-in-one:latest
```

2. Update environment:

```bash
export OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
```

3. Access Jaeger UI: http://localhost:16686

### Prometheus (Metrics)

Update `otel-collector-config.yaml`:

```yaml
exporters:
  prometheus:
    endpoint: "0.0.0.0:8889"

service:
  pipelines:
    metrics:
      receivers: [otlp]
      processors: [batch]
      exporters: [prometheus]
```

### Grafana Tempo (Tracing)

```yaml
exporters:
  otlp/tempo:
    endpoint: tempo:4317
    tls:
      insecure: true

service:
  pipelines:
    traces:
      receivers: [otlp]
      processors: [batch]
      exporters: [otlp/tempo]
```

## Using Tracing in Your Code

### Adding Custom Spans

```rust
use tracing::{info_span, instrument};

#[instrument]
async fn my_function() {
    // Automatic span creation with function name
    tracing::info!("Doing some work");
}

async fn manual_span() {
    let span = info_span!("custom_operation");
    let _guard = span.enter();
    
    tracing::info!("Inside custom span");
    // span ends when _guard is dropped
}
```

### Adding Custom Attributes

```rust
use tracing::{info, Span};

async fn process_user(user_id: &str) {
    let span = Span::current();
    span.record("user.id", user_id);
    span.record("user.action", "login");
    
    info!(user_id = %user_id, "Processing user");
}
```

### Logging with Context

```rust
tracing::info!(
    user_id = %user_id,
    request_id = %request_id,
    "User logged in successfully"
);

tracing::error!(
    error = %err,
    "Failed to connect to database"
);
```

## Docker Compose Example

Add to `docker-compose.yml`:

```yaml
services:
  jaeger:
    image: jaegertracing/all-in-one:latest
    ports:
      - "16686:16686"  # Jaeger UI
      - "4317:4317"    # OTLP gRPC
    environment:
      - COLLECTOR_OTLP_ENABLED=true

  app:
    # ... existing config ...
    environment:
      - OTEL_EXPORTER_OTLP_ENDPOINT=http://jaeger:4317
    depends_on:
      - jaeger
```

## Troubleshooting

### No traces appearing

1. Check OTLP endpoint is reachable:
   ```bash
   telnet localhost 4317
   ```

2. Verify environment variable:
   ```bash
   echo $OTEL_EXPORTER_OTLP_ENDPOINT
   ```

3. Check application logs for errors

### Connection refused

- Ensure OTLP collector is running
- Check firewall rules
- Verify network connectivity between containers

### High overhead

If telemetry causes performance issues:

1. Use sampling:
   ```rust
   // In src/telemetry/mod.rs
   .with_sampler(Sampler::TraceIdRatioBased(0.1)) // Sample 10%
   ```

2. Batch exports (already enabled)
3. Reduce log verbosity:
   ```bash
   export RUST_LOG=warn,adam_template=info
   ```

## Best Practices

1. **Use structured logging**: Include relevant context
2. **Add custom spans** for important operations
3. **Don't over-instrument**: Focus on business-critical paths
4. **Use sampling** in high-traffic production environments
5. **Correlate logs with traces**: Include trace_id in logs
6. **Monitor exporter health**: Check for export failures

## Resources

- [OpenTelemetry Documentation](https://opentelemetry.io/docs/)
- [Tracing Crate Docs](https://docs.rs/tracing/latest/tracing/)
- [OTLP Specification](https://github.com/open-telemetry/opentelemetry-specification/blob/main/specification/protocol/otlp.md)
- [Jaeger Documentation](https://www.jaegertracing.io/docs/)
