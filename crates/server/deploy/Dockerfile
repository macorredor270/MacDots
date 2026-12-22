# From the root of the repository: docker build -f crates/server/deploy/Dockerfile .
FROM rust:1-slim-trixie AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
RUN cargo build --release --locked -p macdots-server

FROM debian:trixie-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && useradd -r -u 10001 -M macdots && mkdir /datos && chown macdots /datos
COPY --from=build /src/target/release/macdots-server /usr/local/bin/
ENV DATOS=/datos
USER macdots
EXPOSE 8787
HEALTHCHECK --interval=60s CMD ["macdots-server", "salud"]
CMD ["macdots-server"]
