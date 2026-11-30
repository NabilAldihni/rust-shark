FROM rust:alpine

# Install networking utilities and development dependencies
RUN apk add --no-cache \
    bash \
    curl \
    iproute2 \
    iputils \
    bind-tools \
    vim \
    tcpdump \
    pkgconf \
    build-base

# Set our working directory
WORKDIR /workspace

ENV CARGO_TARGET_DIR=/tmp/target

COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked \
    && install -m 755 /tmp/target/release/final-project /usr/local/bin/rust-shark \
    && rm -rf /tmp/target

# Keep the container running
CMD ["sh", "-c", "while true; do sleep 3600; done"]
