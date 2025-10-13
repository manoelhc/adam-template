#!/bin/bash
set -e

echo "🚀 Adam Template Quick Start"
echo "=============================="
echo ""

# Check for required tools
echo "📋 Checking prerequisites..."

if ! command -v cargo &> /dev/null; then
    echo "❌ Rust is not installed. Please install from https://rustup.rs/"
    exit 1
fi

if ! command -v docker &> /dev/null; then
    echo "❌ Docker is not installed. Please install from https://docker.com/"
    exit 1
fi

if ! command -v docker-compose &> /dev/null; then
    echo "❌ Docker Compose is not installed."
    exit 1
fi

echo "✅ All prerequisites met!"
echo ""

# Copy environment file
if [ ! -f .env ]; then
    echo "📝 Creating .env file..."
    cp .env.example .env
    echo "✅ .env file created. Please review and update if needed."
else
    echo "ℹ️  .env file already exists. Skipping..."
fi
echo ""

# Start docker services
echo "🐳 Starting Docker services (PostgreSQL and Redis)..."
docker-compose up -d postgres redis

# Wait for services to be ready
echo "⏳ Waiting for services to be ready..."
sleep 5

# Check if services are healthy
if docker-compose ps | grep -q "postgres.*healthy"; then
    echo "✅ PostgreSQL is ready"
else
    echo "⚠️  PostgreSQL may not be ready yet. Waiting a bit more..."
    sleep 5
fi

if docker-compose ps | grep -q "redis.*healthy"; then
    echo "✅ Redis is ready"
else
    echo "⚠️  Redis may not be ready yet. Waiting a bit more..."
    sleep 5
fi

echo ""

# Build the project
echo "🔨 Building the project..."
cargo build
echo "✅ Build complete!"
echo ""

# Run tests
echo "🧪 Running tests..."
cargo test --quiet
echo "✅ All tests passed!"
echo ""

# Start the server
echo "🎉 Everything is ready!"
echo ""
echo "To start the server, run:"
echo "  cargo run"
echo ""
echo "Or use:"
echo "  make run"
echo ""
echo "The server will be available at:"
echo "  - API: http://localhost:3000"
echo "  - Health Check: http://localhost:3000/health"
echo "  - Swagger UI: http://localhost:3000/swagger-ui"
echo ""
echo "To stop services later, run:"
echo "  docker-compose down"
echo ""
echo "For more commands, run:"
echo "  make help"
echo ""
