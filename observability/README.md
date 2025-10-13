# Observability Stack

This directory contains configuration files for the complete observability stack integrated with the adam-template application.

## Components

### 1. Traefik (Reverse Proxy)
- **Purpose**: Reverse proxy, load balancer, and edge router
- **Dashboard**: http://localhost:8080
- **Metrics**: http://localhost:8082/metrics
- **Config**: `traefik/traefik.yml`

Features:
- Automatic service discovery
- HTTP/HTTPS routing
- Prometheus metrics export
- JSON access logs

### 2. Prometheus (Metrics Collection)
- **Purpose**: Time-series metrics collection and storage
- **UI**: http://localhost:9090
- **Config**: `prometheus/prometheus.yml`

Scrapes metrics from:
- Application (if `/metrics` endpoint exists)
- Traefik
- Loki
- Prometheus itself

### 3. Grafana (Visualization)
- **Purpose**: Unified dashboards for metrics, logs, and traces
- **UI**: http://localhost:3001
- **Credentials**: admin/admin
- **Config**: `grafana/datasources.yml`

Pre-configured datasources:
- Prometheus (metrics)
- Loki (logs)
- Tempo (traces)

Features:
- Metrics visualization
- Log exploration
- Trace analysis
- Correlation between logs, metrics, and traces

### 4. Tempo (Distributed Tracing)
- **Purpose**: Distributed tracing backend
- **OTLP Endpoint**: http://tempo:4317 (gRPC)
- **HTTP Endpoint**: http://tempo:4318 (HTTP)
- **Config**: `tempo/tempo-config.yml`

Receives OpenTelemetry traces from the application and provides:
- Trace storage and querying
- Service graph generation
- Trace correlation with logs and metrics

### 5. Loki (Log Aggregation)
- **Purpose**: Log aggregation and querying
- **Endpoint**: http://loki:3100
- **Config**: `loki/loki-config.yml`

Features:
- Efficient log storage
- Label-based indexing
- LogQL query language
- Integration with Grafana

### 6. Promtail (Log Shipping)
- **Purpose**: Ships logs from Docker containers to Loki
- **Config**: `promtail/promtail-config.yml`

Features:
- Automatic Docker service discovery
- Container log collection
- Label extraction from Docker metadata

## Quick Start

### Start All Services

```bash
# From the project root
docker compose up -d
```

### Start Only Observability Stack

```bash
docker compose up -d traefik prometheus grafana loki promtail tempo
```

### View Logs

```bash
# All services
docker compose logs -f

# Specific service
docker compose logs -f grafana
```

### Stop Services

```bash
docker compose down

# Remove volumes (warning: deletes all data)
docker compose down -v
```

## Access URLs

| Service | URL | Credentials |
|---------|-----|-------------|
| Application | http://localhost:80 | - |
| Grafana | http://localhost:3001 | admin/admin |
| Prometheus | http://localhost:9090 | - |
| Traefik Dashboard | http://localhost:8080 | - |
| Tempo | http://localhost:3200 | - |

## Configuration Files

All configuration files are mounted read-only from this directory:

```
observability/
├── traefik/
│   └── traefik.yml          # Traefik configuration
├── prometheus/
│   └── prometheus.yml       # Prometheus scrape configs
├── grafana/
│   └── datasources.yml      # Grafana datasource provisioning
├── tempo/
│   └── tempo-config.yml     # Tempo tracing configuration
├── loki/
│   └── loki-config.yml      # Loki log aggregation config
└── promtail/
    └── promtail-config.yml  # Promtail log shipping config
```

## Using the Observability Stack

### Viewing Application Traces in Grafana

1. Open Grafana: http://localhost:3001
2. Navigate to Explore
3. Select "Tempo" as the datasource
4. Use the search or query builder to find traces

### Viewing Application Logs in Grafana

1. Open Grafana: http://localhost:3001
2. Navigate to Explore
3. Select "Loki" as the datasource
4. Use LogQL to query logs, e.g.: `{container="adam-app"}`

### Viewing Metrics in Grafana

1. Open Grafana: http://localhost:3001
2. Navigate to Explore
3. Select "Prometheus" as the datasource
4. Use PromQL to query metrics

### Viewing Metrics in Prometheus

1. Open Prometheus: http://localhost:9090
2. Use the query interface to explore metrics
3. View targets at: http://localhost:9090/targets

### Monitoring Services with Traefik

1. Open Traefik Dashboard: http://localhost:8080
2. View HTTP routers, services, and middlewares
3. Monitor service health

## Customization

### Adding More Scrape Targets to Prometheus

Edit `prometheus/prometheus.yml`:

```yaml
scrape_configs:
  - job_name: 'my-service'
    static_configs:
      - targets: ['my-service:9090']
```

### Modifying Log Labels in Promtail

Edit `promtail/promtail-config.yml`:

```yaml
relabel_configs:
  - source_labels: ['__meta_docker_container_label_my_label']
    target_label: 'my_label'
```

### Changing Grafana Admin Password

Set environment variable in `docker-compose.yml`:

```yaml
grafana:
  environment:
    - GF_SECURITY_ADMIN_PASSWORD=your-secure-password
```

## Data Persistence

The following volumes are created for data persistence:

- `prometheus_data`: Prometheus time-series data
- `loki_data`: Loki log data
- `tempo_data`: Tempo trace data
- `grafana_data`: Grafana dashboards and settings

## Troubleshooting

### Service Won't Start

Check logs:
```bash
docker compose logs service-name
```

### Can't Access Dashboard

Ensure ports are not already in use:
```bash
netstat -tuln | grep -E ':(80|3001|8080|9090)'
```

### No Data Appearing

1. Check service health:
   ```bash
   docker compose ps
   ```

2. Verify network connectivity:
   ```bash
   docker compose exec app ping prometheus
   ```

3. Check application configuration:
   ```bash
   docker compose exec app env | grep OTEL
   ```

### High Resource Usage

If the observability stack uses too many resources:

1. Reduce retention periods in configs
2. Adjust scrape intervals in Prometheus
3. Limit log collection in Promtail
4. Use sampling in the application

## Resources

- [Traefik Documentation](https://doc.traefik.io/traefik/)
- [Prometheus Documentation](https://prometheus.io/docs/)
- [Grafana Documentation](https://grafana.com/docs/)
- [Tempo Documentation](https://grafana.com/docs/tempo/)
- [Loki Documentation](https://grafana.com/docs/loki/)
- [Promtail Documentation](https://grafana.com/docs/loki/latest/clients/promtail/)
