# Simple build - use rust:latest for compatibility
FROM rust:latest as builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

# Copy entire project
COPY . .

# Build
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*

# Copy binary
COPY --from=builder /app/target/release/central-api /app/central-api

# Environment
ENV DATABASE_URL=postgres://postgres:postgres@postgres:5432/central_api
ENV SERVER_PORT=8080
ENV RUST_LOG=info

EXPOSE 8080

CMD ["./central-api"]
