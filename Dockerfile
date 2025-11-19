# Build stage
FROM rust:1.75-slim-bullseye AS builder

WORKDIR /app

# Install dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy manifests
COPY Cargo.toml Cargo.lock* ./

# Copy source code
COPY src ./src

# Build release binary
RUN cargo build --release

# Runtime stage
FROM debian:bullseye-slim

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy binary from builder
COPY --from=builder /app/target/release/image-metadata-stripper /usr/local/bin/

# Create directories for input/output
RUN mkdir -p /images /output

WORKDIR /data

ENTRYPOINT ["image-metadata-stripper"]
CMD ["--help"]
