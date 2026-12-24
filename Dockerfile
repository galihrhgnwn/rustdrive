# syntax=docker/dockerfile:1
# Multi-stage build: compile in a full Rust image, then copy the static
# binary into a slim Debian runtime. The default listen port is 6767.
FROM rust:1-slim-bookworm AS builder
WORKDIR /app

# Native dependencies for the sqlite and TLS crates.
RUN apt-get update \
    && apt-get install -y --no-install-recommends \
       build-essential pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests first for better layer caching.
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY static ./static

RUN cargo build --release --locked

FROM debian:bookworm-slim
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
       ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --system rustdrive \
    && useradd --system --gid rustdrive --home-dir /app rustdrive

COPY --from=builder /app/target/release/rustdrive /usr/local/bin/rustdrive
COPY static ./static

RUN mkdir -p /data && chown -R rustdrive:rustdrive /app /data

USER rustdrive

ENV RUSTDRIVE_PORT=6767 \
    RUSTDRIVE_DATA_DIR=/data \
    RUSTDRIVE_ASSETS_DIR=/app/static

VOLUME ["/data"]
EXPOSE 6767

HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 \
  CMD curl -fsS http://127.0.0.1:6767/app || exit 1

ENTRYPOINT ["rustdrive"]
