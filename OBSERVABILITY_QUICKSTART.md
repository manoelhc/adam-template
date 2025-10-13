# Observability Stack Quick Start Guide

This guide will help you get the complete observability stack up and running quickly.

## Prerequisites

- Docker and Docker Compose installed
- At least 4GB of free RAM for all services

## Starting the Observability Stack

### Option 1: Start Everything (Recommended)

Start the complete stack including the application, databases, and all observability tools:

```bash
docker compose up -d
```

### Option 2: Start Only Observability Services

If you're running the app locally and only need the observability tools:

```bash
# Start databases first (required by app)
docker compose up -d postgres redis

# Start observability stack
docker compose up -d traefik prometheus grafana loki promtail tempo
```

## Accessing the Services

Once all services are running, you can access:

| Service | URL | Purpose | Credentials |
|---------|-----|---------|-------------|
| **Grafana** | http://localhost:3001 | Unified dashboards for metrics, logs, and traces | admin / admin |
| **Prometheus** | http://localhost:9090 | Metrics collection and querying | - |
| **Traefik Dashboard** | http://localhost:8080 | Service routing and health | - |
| **Application** | http://localhost:80 | Your app (via Traefik) | - |

> **Note**: Tempo and Loki are backend services and are accessed through Grafana.

## Verifying the Installation

### Check Service Health

```bash
# View all running services
docker compose ps

# View logs from all services
docker compose logs -f

# View logs from a specific service
docker compose logs -f grafana
```

### Test Individual Services

```bash
# Test Prometheus
curl http://localhost:9090/-/healthy

# Test Loki
curl http://localhost:3100/ready

# Test Tempo
curl http://localhost:3200/ready

# Test Grafana
curl http://localhost:3001/api/health
```

## Using Grafana

### First Login

1. Open http://localhost:3001 in your browser
2. Login with:
   - Username: `admin`
   - Password: `admin`
3. (Optional) Change the default password when prompted

### Exploring Your Data

#### Viewing Logs (Loki)

1. Click on "Explore" in the left menu (compass icon)
2. Select "Loki" from the datasource dropdown
3. Use LogQL queries to filter logs:
   ```
   {container="adam-app"}
   {container="adam-app"} |= "error"
   {container="adam-postgres"}
   ```

#### Viewing Metrics (Prometheus)

1. Click on "Explore"
2. Select "Prometheus" from the datasource dropdown
3. Use PromQL queries:
   ```
   up
   traefik_service_requests_total
   prometheus_tsdb_head_samples_appended_total
   ```

#### Viewing Traces (Tempo)

1. Click on "Explore"
2. Select "Tempo" from the datasource dropdown
3. Use the trace search or query by trace ID
4. Traces are automatically correlated with logs and metrics

### Creating Dashboards

1. Click "+" in the left menu
2. Select "Dashboard"
3. Click "Add visualization"
4. Select a datasource (Prometheus, Loki, or Tempo)
5. Build your query and save the panel

## Common Operations

### Starting Services

```bash
# Start all services
docker compose up -d

# Start specific services
docker compose up -d grafana prometheus
```

### Stopping Services

```bash
# Stop all services
docker compose down

# Stop but keep data
docker compose stop

# Stop and remove all data
docker compose down -v
```

### Viewing Logs

```bash
# Follow logs from all services
docker compose logs -f

# View logs from specific service
docker compose logs grafana

# View last 100 lines
docker compose logs --tail=100 tempo
```

### Restarting Services

```bash
# Restart a specific service
docker compose restart grafana

# Restart all services
docker compose restart
```

## Troubleshooting

### Service Won't Start

```bash
# Check service logs
docker compose logs <service-name>

# Check if ports are already in use
netstat -tuln | grep -E ':(80|3001|8080|9090|3100|3200|4317)'
```

### Can't Access Dashboard

1. Verify the service is running:
   ```bash
   docker compose ps
   ```

2. Check service logs:
   ```bash
   docker compose logs grafana
   ```

3. Test connectivity:
   ```bash
   curl http://localhost:3001/api/health
   ```

### Out of Memory

If you're running out of memory:

1. Reduce the number of services:
   ```bash
   # Run only essential observability tools
   docker compose up -d prometheus grafana loki
   ```

2. Allocate more memory to Docker Desktop (Settings > Resources)

3. Reduce data retention in configurations

### Service is Unhealthy

```bash
# Check health status
docker compose ps

# View service logs
docker compose logs <service-name>

# Restart the service
docker compose restart <service-name>
```

## Advanced Configuration

### Customizing Grafana

Edit `docker-compose.yml` to change Grafana settings:

```yaml
grafana:
  environment:
    - GF_SECURITY_ADMIN_PASSWORD=your-secure-password
    - GF_USERS_ALLOW_SIGN_UP=true
    - GF_SERVER_ROOT_URL=http://grafana.yourdomain.com
```

### Adding More Scrape Targets to Prometheus

Edit `observability/prometheus/prometheus.yml`:

```yaml
scrape_configs:
  - job_name: 'my-new-service'
    static_configs:
      - targets: ['my-service:9090']
```

Then restart Prometheus:
```bash
docker compose restart prometheus
```

### Changing Log Retention

Edit `observability/loki/loki-config.yml` and adjust the compactor settings.

## Next Steps

1. **Explore Pre-configured Datasources**: Grafana comes with Prometheus, Loki, and Tempo pre-configured
2. **Import Dashboards**: Check out [Grafana Dashboards](https://grafana.com/grafana/dashboards/) for pre-built dashboards
3. **Set up Alerts**: Configure alerting rules in Prometheus or Grafana
4. **Customize Configs**: Adjust scrape intervals, retention periods, and other settings
5. **Add Custom Metrics**: Instrument your application to expose custom metrics

## Resources

- [Observability Stack Documentation](observability/README.md)
- [OpenTelemetry Guide](docs/OPENTELEMETRY.md)
- [Grafana Documentation](https://grafana.com/docs/)
- [Prometheus Documentation](https://prometheus.io/docs/)
- [Loki Documentation](https://grafana.com/docs/loki/)
- [Tempo Documentation](https://grafana.com/docs/tempo/)
- [Traefik Documentation](https://doc.traefik.io/traefik/)

## Getting Help

If you encounter issues:

1. Check the service logs: `docker compose logs <service>`
2. Review the [observability/README.md](observability/README.md)
3. Check the official documentation for each service
4. Open an issue on the GitHub repository
