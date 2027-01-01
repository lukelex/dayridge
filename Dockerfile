FROM rust:1.94-bookworm AS base
WORKDIR /dayridge

FROM base AS build
COPY . .
RUN cargo build --locked --release

FROM build AS check
RUN rustup toolchain install 1.81.0 --profile minimal
CMD ["bash", "scripts/check"]

FROM base AS benchmark
RUN apt-get update && apt-get install -y --no-install-recommends \
    libgtk-4-dev librsvg2-common libdbus-1-dev libcurl4-openssl-dev \
    libpulse-dev libudev-dev libsqlite3-dev libunistring-dev libplist-dev \
    && rm -rf /var/lib/apt/lists/*
ENV DAYRIDGE_DOTFILES=/dotfiles
RUN git config --global --add safe.directory /dotfiles \
    && git config --global --add safe.directory /dayridge
CMD ["cargo", "test", "--locked", "--lib", "daylight_budget", "--", "--ignored", "--nocapture"]

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends libgdk-pixbuf-2.0-0 \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /dayridge/target/release/dayridge /usr/local/bin/
WORKDIR /output
ENTRYPOINT ["dayridge"]
CMD ["--help"]
