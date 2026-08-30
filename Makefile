.DEFAULT_GOAL := help
.PHONY: help all build check test lint fmt fmt-check clean dev-setup up down logs redis-clear gate-check lint-docs docker-build-all build-release build-wheels

# Display help
help:
	@printf "\n\033[1;36mUmbrust — High-Throughput Distributed Scraping Engine\033[0m\n\n"
	@printf "\033[1mUsage:\033[0m make <target> [OPTIONS]\n\n"
	@printf "\033[1;33mQuality Gates:\033[0m\n"
	@printf "  \033[32mcheck\033[0m              Run workspace type checks\n"
	@printf "  \033[32mtest\033[0m               Run all workspace unit and integration tests\n"
	@printf "  \033[32mlint\033[0m               Run clippy with strict compiler warnings (-D warnings)\n"
	@printf "  \033[32mfmt-check\033[0m          Verify Rust code formatting against rustfmt.toml\n"
	@printf "  \033[32mgate-check\033[0m         Run all quality gates, linters, doc links, and tests\n\n"
	@printf "\033[1;33mProduction Build Targets:\033[0m\n"
	@printf "  \033[32mbuild-release\033[0m      Build optimized release binaries for all CLI and worker binaries\n"
	@printf "  \033[32mbuild-wheels\033[0m       Build Python binary wheels using maturin\n"
	@printf "  \033[32mdocker-build-all\033[0m   Build Docker CLI and Worker multi-arch container images\n\n"
	@printf "\033[1;33mInfrastructure (Docker Compose):\033[0m\n"
	@printf "  \033[32mup\033[0m                 Start Redis, Prometheus, and Jaeger services in background\n"
	@printf "  \033[32mdown\033[0m               Stop and teardown infrastructure containers\n"
	@printf "  \033[32mlogs\033[0m               Follow infrastructure logs\n"
	@printf "  \033[32mredis-clear\033[0m        Flush Redis database keys\n\n"

all: gate-check

build:
	cargo build --workspace

build-release:
	cargo build --release --workspace

build-wheels:
	maturin build --release --manifest-path crates/umbrust-py/Cargo.toml

docker-build-all:
	docker build -t umbrust-cli:latest -f deploy/docker/Dockerfile.cli .
	docker build -t umbrust-worker:latest -f deploy/docker/Dockerfile.worker .

check:
	cargo check --workspace --all-targets

test:
	RUST_BACKTRACE=1 cargo test --workspace --all-targets -- --nocapture
	@PYTHONPATH=crates/umbrust-py/python python3 -m pytest crates/umbrust-py/tests/
	@cd crates/umbrust-ui/ui && npm test

lint:
	cargo clippy --workspace --all-targets --all-features -- -D warnings

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

lint-docs:
	@bash scripts/check-doc-links.sh
	@bash scripts/check-env-sync.sh
	@bash scripts/check-docs-code-sync.sh

coverage:
	cargo llvm-cov --workspace --ignore-filename-regex "umbrust-py|main\.rs|shell\.rs" --fail-under-lines 87

gate-check: fmt-check lint-docs check lint test coverage
	@echo "All Umbrust pre-commit gates passed successfully."

clean:
	cargo clean

dev-setup:
	@which cargo > /dev/null || (echo "Rust toolchain missing. Run rustup." && exit 1)
	@which cmake > /dev/null || (echo "CMake missing. Required for BoringSSL." && exit 1)
	@echo "Toolchain prerequisites satisfied."

up:
	docker compose up --build -d

down:
	docker compose down

logs:
	docker compose logs -f

studio-logs:
	docker compose logs -f studio

redis-clear:
	docker compose exec redis redis-cli FLUSHALL
