FROM rust:1.100 AS build

WORKDIR /usr/src/linea-rs
COPY . .

RUN cargo install --path .

FROM debian:13-slim
COPY --from=build /usr/local/cargo/bin/linea-rs /usr/local/bin/linea-rs
CMD ["linea-rs"]