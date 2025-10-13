# Makefile for adam-template

.PHONY: help build test lint format clean docker-up docker-down docker-observability run dev

help: ## Show this help message
	@echo 'Usage: make [target]'
	@echo ''
	@echo 'Available targets:'
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "  %-20s %s\n", $$1, $$2}'

build: ## Build the project
	cargo build --release

test: ## Run all tests
	cargo test

lint: ## Run clippy linter
	cargo clippy -- -D warnings

format: ## Format code with rustfmt
	cargo fmt --all

format-check: ## Check if code is formatted
	cargo fmt --all -- --check

check: ## Run cargo check
	cargo check

clean: ## Clean build artifacts
	cargo clean

docker-up: ## Start docker containers (postgres and redis)
	docker compose up -d postgres redis

docker-down: ## Stop docker containers
	docker compose down

docker-build: ## Build docker image
	docker compose build

docker-run: ## Run the application in docker
	docker compose up

docker-observability: ## Start the full observability stack
	docker compose up -d traefik prometheus grafana loki promtail tempo

docker-all: ## Start all services including observability
	docker compose up -d

docker-logs: ## View logs from all services
	docker compose logs -f

docker-status: ## Show status of all services
	docker compose ps

run: docker-up ## Run the application locally
	cargo run

dev: ## Run the application in development mode with auto-reload
	cargo watch -x run

ci: format-check lint test ## Run all CI checks locally

install-tools: ## Install development tools
	cargo install cargo-watch
	cargo install sqlx-cli --no-default-features --features postgres
	pip install pre-commit

setup-hooks: ## Setup git pre-commit hooks
	pre-commit install
	pre-commit install --hook-type commit-msg

migrate-up: ## Run database migrations
	sqlx migrate run --database-url postgres://postgres:postgres@localhost:5432/adam_db

migrate-down: ## Revert last migration
	sqlx migrate revert --database-url postgres://postgres:postgres@localhost:5432/adam_db
