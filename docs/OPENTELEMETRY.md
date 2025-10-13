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

The docker-compose.yml includes a complete observability stack with the following components:

### Tempo (Distributed Tracing)

Tempo is pre-configured to receive OTLP traces from the application:

- **Endpoint**: http://tempo:4317 (OTLP gRPC)
- **UI**: Available through Grafana
- **Configuration**: `observability/tempo/tempo-config.yml`

The application automatically sends traces to Tempo when running with docker-compose.

### Prometheus (Metrics)

Prometheus scrapes metrics from:
- The application (if `/metrics` endpoint is available)
- Traefik metrics
- Loki metrics
- Its own metrics

**Configuration**: `observability/prometheus/prometheus.yml`

Access Prometheus UI: http://localhost:9090

### Loki & Promtail (Log Aggregation)

**Loki** stores and indexes logs from all containers:
- **Endpoint**: http://loki:3100
- **Configuration**: `observability/loki/loki-config.yml`

**Promtail** ships logs from Docker containers to Loki:
- Automatically discovers all containers
- Adds labels for container name and stream
- **Configuration**: `observability/promtail/promtail-config.yml`

### Grafana (Visualization)

Grafana provides unified dashboards for:
- **Metrics**: From Prometheus
- **Logs**: From Loki
- **Traces**: From Tempo

**Access**: http://localhost:3001 (admin/admin)

Pre-configured datasources:
- Prometheus (metrics)
- Loki (logs)
- Tempo (traces with log/metric correlation)

### Traefik (Reverse Proxy & Metrics)

Traefik provides:
- Reverse proxy for the application
- Automatic service discovery
- Metrics exposure for Prometheus
- Dashboard for monitoring routes

**Dashboard**: http://localhost:8080
**Metrics**: http://localhost:8082/metrics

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

The project includes a complete observability stack in `docker-compose.yml`:

```yaml
services:
  # Reverse Proxy
  traefik:        # Dashboard: http://localhost:8080
  
  # Application
  app:            # API: http://localhost:80 (via Traefik)
  
  # Observability Stack
  tempo:          # Distributed tracing backend
  prometheus:     # Metrics collection: http://localhost:9090
  loki:           # Log aggregation
  promtail:       # Log shipping to Loki
  grafana:        # Dashboards: http://localhost:3001
```

### Starting the Observability Stack

```bash
# Start all services including observability
docker compose up -d

# Start only the observability stack
docker compose up -d traefik prometheus grafana loki promtail tempo

# View logs
docker compose logs -f grafana
```

### Accessing the Services

- **Application**: http://localhost:80 (via Traefik)
- **Grafana**: http://localhost:3001 (admin/admin)
- **Prometheus**: http://localhost:9090
- **Traefik Dashboard**: http://localhost:8080
- **Tempo**: http://localhost:3200

The app automatically exports traces to Tempo via the `OTEL_EXPORTER_OTLP_ENDPOINT` environment variable.

### Grafana Datasources

Grafana is pre-configured with the following datasources:
- **Prometheus**: Metrics from app, Traefik, and other services
- **Loki**: Aggregated logs from all containers
- **Tempo**: Distributed traces with correlation to logs and metrics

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
