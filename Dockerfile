FROM rust:1.97-slim

RUN apt-get update && apt-get install -y \
    iproute2 \
    netcat-openbsd \
    procps \
    gdb \
    && rm -rf /var/lib/apt/lists/*

COPY . .

WORKDIR /app

CMD ["tail", "-f", "/dev/null"]