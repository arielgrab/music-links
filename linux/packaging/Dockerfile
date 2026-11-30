# Ubuntu 24.04 é a base do Pop!_OS 24.04: compilar aqui garante a mesma versão da glibc.
FROM --platform=linux/amd64 ubuntu:24.04
RUN apt-get update -qq \
 && apt-get install -y -qq --no-install-recommends \
    ca-certificates curl build-essential cmake pkgconf dpkg-dev \
    libexpat1-dev libfontconfig-dev libfreetype-dev libxkbcommon-dev libgtk-4-dev libadwaita-1-dev \
 && rm -rf /var/lib/apt/lists/*
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
ENV PATH=/root/.cargo/bin:$PATH
ENV CARGO_TARGET_DIR=/target
WORKDIR /src
