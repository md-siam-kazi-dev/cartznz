# Cartznz backend — multi-stage production image.
#
# NOTE (Phase 7): this Dockerfile is provided as deployment config.
# It has NOT been built on the dev VM (no Docker available there);
# first build happens in CI or on the target host — see
# docs/DEPLOYMENT.md.
#
# Stage 1: build the release binaries (API + seed_admin + seed_catalog).
FROM rust:1-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --bins \
    && strip target/release/cartznz-backend target/release/seed_admin target/release/seed_catalog

# Stage 2: slim runtime, non-root.
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 cartznz
COPY --from=builder /app/target/release/cartznz-backend /usr/local/bin/cartznz-backend
COPY --from=builder /app/target/release/seed_admin /usr/local/bin/seed_admin
COPY --from=builder /app/target/release/seed_catalog /usr/local/bin/seed_catalog
USER cartznz
ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8080 \
    APP_ENV=production
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=20s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/health || exit 1
CMD ["cartznz-backend"]
