# ============================
# 1. Builder stage
# ============================
FROM rust:latest AS builder

WORKDIR /app

# Copy Cargo files first (better caching)
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Build in release mode
RUN cargo build --release

# ============================
# 2. Final runtime stage
# ============================
FROM debian:stable-slim

WORKDIR /app

# Copy the compiled binary
COPY --from=builder /app/target/release/mylang /app/mylang

# Expose the server port
EXPOSE 3000

# Run the server
CMD ["./mylang"]
