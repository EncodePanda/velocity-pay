FROM rust:1.88 AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends protobuf-compiler \
    && rm -rf /var/lib/apt/lists/*

# Copy workspace manifests for dependency caching
COPY Cargo.toml Cargo.lock ./
COPY shared/Cargo.toml shared/Cargo.toml
COPY payments-api/Cargo.toml payments-api/Cargo.toml
COPY payment-orchestrator/Cargo.toml payment-orchestrator/Cargo.toml
COPY payment-orchestrator/build.rs payment-orchestrator/build.rs
COPY risk-engine/Cargo.toml risk-engine/Cargo.toml
COPY risk-engine/build.rs risk-engine/build.rs
COPY customer-profile/Cargo.toml customer-profile/Cargo.toml
COPY proto proto

# Create stub source files for dependency caching
RUN mkdir -p shared/src && echo "pub fn _stub() {}" > shared/src/lib.rs \
    && mkdir -p payments-api/src && echo "fn main() {}" > payments-api/src/main.rs \
    && mkdir -p payment-orchestrator/src && echo "fn main() {}" > payment-orchestrator/src/main.rs \
    && mkdir -p risk-engine/src && echo "fn main() {}" > risk-engine/src/main.rs \
    && mkdir -p customer-profile/src && echo "fn main() {}" > customer-profile/src/main.rs
RUN cargo build --release -p risk-engine \
    && rm -rf risk-engine/src \
    && rm -f target/release/deps/risk_engine* \
    && rm -f target/release/risk-engine

# Copy real source
COPY risk-engine/src risk-engine/src
RUN cargo build --release -p risk-engine

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/risk-engine /usr/local/bin/risk-engine

CMD ["risk-engine"]
