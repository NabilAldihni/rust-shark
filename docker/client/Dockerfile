FROM rust:alpine

RUN apk add --no-cache \
    bash \
    curl \
    iproute2 \
    iputils \
    bind-tools \
    vim \
    tcpdump \
    pkgconf \
    build-base \
    tmux

WORKDIR /workspace

ENV CARGO_TARGET_DIR=/tmp/target

COPY Cargo.toml Cargo.lock ./
COPY src ./src
# RUN cargo build --release --locked \
#     && install -m 755 /tmp/target/release/final-project /usr/local/bin/rust-shark \
#     && rm -rf /tmp/target

CMD ["sleep", "infinity"]
