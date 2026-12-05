FROM rust:1.100 AS build

WORKDIR /usr/src/linea-rs
COPY . .

RUN cargo install --path .

FROM debian:13-slim
RUN apt update && apt install -y curl
COPY --from=build /usr/local/cargo/bin/linea-rs /usr/local/bin/linea-rs
CMD ["linea-rs"]
HEALTHCHECK --interval=1m --timeout=5s CMD curl -f http://localhost:3000/health || exit 1
