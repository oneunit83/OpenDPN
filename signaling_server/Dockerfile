FROM rust:1.86-slim AS builder

WORKDIR /app

# Установка зависимостей
RUN apt-get update && apt-get install -y \
    pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Копируем исходники
COPY Cargo.toml Cargo.lock* ./
COPY src ./src

# Сборка
RUN cargo build --release -p signaling_server

# Финальный образ
FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/signaling_server /usr/local/bin/signaling_server
COPY config.json ./config.json

EXPOSE 9000

CMD ["signaling_server"]