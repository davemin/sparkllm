FROM --platform=linux/arm64 ubuntu:24.04

ENV DEBIAN_FRONTEND=noninteractive
ENV SPARKLLM_CONFIG=/app/configs/sparkllm.example.toml

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    git \
    build-essential \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

RUN curl https://sh.rustup.rs -sSf | sh -s -- -y --profile minimal
ENV PATH="/root/.cargo/bin:${PATH}"

WORKDIR /app
COPY . /app
RUN cargo build --release

EXPOSE 11435
VOLUME ["/root/.sparkllm/models", "/root/.sparkllm/cache", "/root/.sparkllm/offload"]

CMD ["/app/target/release/sparkllm", "serve"]
