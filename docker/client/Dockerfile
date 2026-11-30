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

# Keep the container running
CMD ["sh", "-c", "while true; do sleep 3600; done"]
