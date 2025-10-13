# adam-template

Template for Rust/Axum REST API applications with PostgreSQL and Redis.

## Features

- ✅ **REST API** with Axum web framework
- ✅ **PostgreSQL** integration with SQLx
- ✅ **Redis** integration for caching
- ✅ **JWT Authentication** middleware
- ✅ **CORS** middleware
- ✅ **OpenAPI/Swagger** documentation
- ✅ **OpenTelemetry** (metrics, tracing, logging)
- ✅ **Complete Observability Stack** (Traefik, Prometheus, Grafana, Loki, Tempo)
- ✅ **Unit Tests** in separate test files
- ✅ **CI Pipeline** with GitHub Actions
- ✅ **Pre-commit Hooks** for code quality
- ✅ **Docker** support with docker-compose
- ✅ **Database Migrations** with SQLx

## Prerequisites

- Rust 1.70+ ([Install Rust](https://rustup.rs/))
- Docker and Docker Compose (for running PostgreSQL and Redis)
- (Optional) sqlx-cli for manual migrations: `cargo install sqlx-cli`

## Quick Start

### Option 1: Automated Setup (Recommended)

Run the quickstart script for automated setup:

```bash
./quickstart.sh
```

This script will:
- Check prerequisites
- Create `.env` file
- Start Docker services
- Build the project
- Run tests

### Option 2: Manual Setup

### 1. Clone and Setup

```bash
git clone https://github.com/manoelhc/adam-template.git
cd adam-template

# Copy the example environment file
cp .env.example .env
```

### 2. Start Dependencies with Docker Compose

```bash
docker-compose up -d postgres redis
```

### 3. Run the Application

```bash
cargo run
```

The server will start on `http://localhost:3000`

## API Endpoints

### Health Check
- `GET /health` - Health check endpoint

### Users (PostgreSQL)
- `GET /api/users` - List all users
- `POST /api/users` - Create a new user

### Cache (Redis)
- `POST /api/cache` - Set a cache value
- `GET /api/cache/{key}` - Get a cache value

### Documentation
- `GET /swagger-ui` - Swagger UI for interactive API documentation

## Development

### Using Make Commands

The project includes a Makefile for common development tasks:

```bash
make help          # Show all available commands
make build         # Build the project
make test          # Run tests
make lint          # Run clippy
make format        # Format code
make docker-up     # Start docker services
make run           # Start docker and run the app
make ci            # Run all CI checks locally
```

For a full list of commands, run `make help`.

### Running Tests

```bash
# Start test dependencies
docker-compose up -d postgres redis

# Run tests
cargo test
```

### Code Quality

```bash
# Format code
cargo fmt

# Run linter
cargo clippy

# Run all checks
cargo fmt --check && cargo clippy -- -D warnings && cargo test
```

### Pre-commit Hooks

Install pre-commit hooks to automatically check code quality:

```bash
# Install pre-commit (if not already installed)
pip install pre-commit

# Install the git hooks
pre-commit install

# Run manually
pre-commit run --all-files
```

### Database Migrations

Migrations are automatically run on application startup. To manually manage migrations:

```bash
# Install sqlx-cli
cargo install sqlx-cli --no-default-features --features postgres

# Create a new migration
sqlx migrate add <migration_name>

# Run migrations
sqlx migrate run --database-url postgres://postgres:postgres@localhost:5432/adam_db

# Revert last migration
sqlx migrate revert --database-url postgres://postgres:postgres@localhost:5432/adam_db
```

## Docker Deployment

### Using Pre-built Images from GitHub Container Registry

```bash
# Pull the latest image
docker pull ghcr.io/manoelhc/adam-template:latest

# Run the container
docker run -d \
  -p 3000:3000 \
  -e DATABASE_URL=postgres://user:pass@host:5432/db \
  -e REDIS_URL=redis://host:6379 \
  -e JWT_SECRET=your-secret \
  --name adam-template \
  ghcr.io/manoelhc/adam-template:latest

# Or use a specific version
docker pull ghcr.io/manoelhc/adam-template:1.0.0
```

### Build and Run with Docker Compose

The project includes a complete observability stack with Traefik, Prometheus, Grafana, Loki, and Tempo.

```bash
# Build and start all services (app + databases + observability)
docker compose up --build

# Run in detached mode
docker compose up -d --build

# Start only databases (for local development)
docker compose up -d postgres redis

# Start the full observability stack
docker compose up -d traefik prometheus grafana loki promtail tempo

# Stop all services
docker compose down

# Stop and remove volumes
docker compose down -v
```

**Access Points:**
- Application (via Traefik): http://localhost:80
- Grafana (Dashboards): http://localhost:3001 (admin/admin)
- Prometheus (Metrics): http://localhost:9090
- Traefik Dashboard: http://localhost:8080
- Swagger UI: http://localhost:80/swagger-ui

See [observability/README.md](observability/README.md) for detailed documentation on the observability stack.


### Build Docker Image Locally

```bash
docker build -t adam-template .
```

## Configuration

Configuration is managed through environment variables. See `.env.example` for all available options:

| Variable | Description | Default |
|----------|-------------|---------|
| `SERVER_HOST` | Server bind address | `0.0.0.0` |
| `SERVER_PORT` | Server port | `3000` |
| `DATABASE_URL` | PostgreSQL connection string | `postgres://postgres:postgres@localhost:5432/adam_db` |
| `REDIS_URL` | Redis connection string | `redis://localhost:6379` |
| `JWT_SECRET` | Secret key for JWT tokens | `change-this-secret-in-production` |
| `RUST_LOG` | Logging level | `info,adam_template=debug` |

## JWT Authentication

The template includes JWT middleware that can be enabled for protected routes. To use it:

1. Generate a JWT token with your secret
2. Include the token in the `Authorization` header: `Bearer <token>`
3. Uncomment the protected route example in `src/main.rs`

For detailed examples, code snippets, and best practices, see [docs/JWT_AUTH.md](docs/JWT_AUTH.md).

Example JWT generation (using jsonwebtoken):

```rust
use jsonwebtoken::{encode, Header, EncodingKey};
use crate::models::Claims;

let claims = Claims {
    sub: "user_id".to_string(),
    exp: (chrono::Utc::now() + chrono::Duration::hours(24)).timestamp() as usize,
};

let token = encode(
    &Header::default(),
    &claims,
    &EncodingKey::from_secret("your-secret".as_bytes())
)?;
```

## OpenTelemetry & Observability Stack

The template includes a complete observability stack with OpenTelemetry integration:

### Quick Start

```bash
# Start the full observability stack
docker compose up -d

# Access the dashboards
# - Grafana: http://localhost:3001 (admin/admin)
# - Prometheus: http://localhost:9090
# - Traefik Dashboard: http://localhost:8080
```

### Stack Components

- **Traefik**: Reverse proxy and load balancer with automatic service discovery
- **Prometheus**: Metrics collection from all services
- **Grafana**: Unified dashboards for metrics, logs, and traces
- **Loki**: Log aggregation and querying
- **Promtail**: Automatic log collection from Docker containers
- **Tempo**: Distributed tracing backend with OTLP support

### Integration

The application automatically sends:
- **Traces** to Tempo via OTLP (configured in `OTEL_EXPORTER_OTLP_ENDPOINT`)
- **Logs** to Loki via Promtail (automatic)
- **Metrics** to Prometheus (if exposed on `/metrics`)

All data is pre-configured and accessible through Grafana with full correlation between logs, metrics, and traces.

### Documentation

- **Quick Start**: [OBSERVABILITY_QUICKSTART.md](OBSERVABILITY_QUICKSTART.md)
- **Detailed Configuration**: [observability/README.md](observability/README.md)
- **OpenTelemetry Guide**: [docs/OPENTELEMETRY.md](docs/OPENTELEMETRY.md)


## CI/CD

The project includes GitHub Actions workflows for continuous integration and deployment:

### CI Workflow (`.github/workflows/ci.yml`)

Runs on every push and pull request to main:
- Runs tests with PostgreSQL and Redis services
- Checks code formatting with `cargo fmt`
- Runs linter with `cargo clippy`
- Builds the release binary

### Release Workflow (`.github/workflows/release.yml`)

Automatically creates releases on every push to main:
- Analyzes commits using [Conventional Commits](https://www.conventionalcommits.org/)
- Generates semantic version tags (e.g., v1.2.3)
- Creates GitHub releases with changelogs
- Builds and pushes Docker images to GitHub Container Registry

**Version Bumping:**
- `feat:` - Minor version bump (1.0.0 → 1.1.0)
- `fix:`, `perf:` - Patch version bump (1.0.0 → 1.0.1)
- `BREAKING CHANGE:` or `!` - Major version bump (1.0.0 → 2.0.0)

**Docker Images:**
Docker images are automatically published to `ghcr.io/manoelhc/adam-template` with tags:
- `latest` - Latest release
- `1.2.3` - Specific version
- `1.2` - Minor version
- `1` - Major version

For detailed information about the release process, see [docs/RELEASE.md](docs/RELEASE.md).

## Project Structure

```
adam-template/
├── src/
│   ├── config/         # Configuration management
│   ├── handlers/       # API route handlers
│   │   ├── health.rs   # Health check endpoint
│   │   ├── postgres.rs # PostgreSQL examples
│   │   └── redis.rs    # Redis cache examples
│   ├── middleware/     # Custom middleware
│   │   └── auth.rs     # JWT authentication
│   ├── models/         # Data models
│   ├── telemetry/      # OpenTelemetry setup
│   └── main.rs         # Application entry point
├── migrations/         # Database migrations
├── tests/              # Integration tests
├── .github/
│   └── workflows/      # CI/CD pipelines
├── Dockerfile          # Docker image definition
├── docker-compose.yml  # Docker Compose configuration
└── .pre-commit-config.yaml # Pre-commit hooks
```

## License

MIT License - see [LICENSE](LICENSE) file for details.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests and linting
5. Submit a pull request

## Resources

- [Axum Documentation](https://docs.rs/axum/latest/axum/)
- [SQLx Documentation](https://docs.rs/sqlx/latest/sqlx/)
- [Tokio Documentation](https://tokio.rs/)
- [utoipa Documentation](https://docs.rs/utoipa/latest/utoipa/)

