FROM lukemathwalker/cargo-chef:latest-rust-1.100.1-bookworm@sha256:fc04067c9b19eb7da7e5055327fcdb050cf8802ea653ded9b68c59708033f8a5 AS chef
WORKDIR /app

FROM chef AS planner
COPY apps/api/ ./
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
RUN apt-get update \
    && apt-get install -y --no-install-recommends cmake clang \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_TOOLCHAIN=1.100.1 \
    CARGO_PROFILE_RELEASE_LTO=true \
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 \
    CARGO_PROFILE_RELEASE_STRIP=true
COPY --from=planner /app/recipe.json recipe.json
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo chef cook --release --locked --recipe-path recipe.json \
    --bin pandu-api --bin pandu-worker --bin pandu-migration --bin pandu-bootstrap
COPY apps/api/ ./
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    cargo build --release --locked \
    --bin pandu-api --bin pandu-worker --bin pandu-migration --bin pandu-bootstrap

FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f AS runtime
ARG GIT_SHA=unknown
LABEL org.opencontainers.image.revision=$GIT_SHA
WORKDIR /app
COPY --from=builder /app/target/release/pandu-api /app/target/release/pandu-worker /app/target/release/pandu-migration /app/target/release/pandu-bootstrap /usr/local/bin/
COPY apps/api/crates/bootstrap/seed /app/seed
ENV PANDU_API_ADDR=0.0.0.0:8080 \
    PANDU_SEED_DIR=/app/seed
EXPOSE 8080
USER 65532:65532
HEALTHCHECK --interval=15s --timeout=5s --start-period=10s --retries=3 \
    CMD ["/usr/local/bin/pandu-api", "health"]
CMD ["/usr/local/bin/pandu-api"]
