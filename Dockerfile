# OiCamelCase — OpenIDEA plugin build/test environment.
#
# The SDK's workspace declares rust-version = 1.96 and edition 2024.
#
#   docker build -t oi-camelcase .                  # test stage (default)
#   docker build --target tools -t oi-tools .       # stage with the openidea-plugin CLI deps
#
#   docker run --rm -v "$PWD":/build -w /build oi-camelcase cargo test
#   docker run --rm -v "$PWD":/build -w /build oi-camelcase \
#     cargo build --release --target wasm32-wasip2
#
#   # install the CLI once into a named volume (or build the tools image and use it directly)
#   docker run --rm -v oi-tools:/tools -v oi-cargo:/usr/local/cargo oi-tools \
#     cargo install --locked --git https://github.com/l0ng-ai/openidea --tag v0.1.56 \
#       ide-host --bin openidea-plugin --root /tools

FROM rust:1.96-slim AS base
RUN rustup target add wasm32-wasip2

# The openidea-plugin CLI (crate ide-host) builds sqlite, rustls/ring and reqwest,
# so it needs a C toolchain, pkg-config and OpenSSL headers.
FROM base AS tools
RUN apt-get update \
 && apt-get install -y --no-install-recommends build-essential pkg-config libssl-dev ca-certificates git \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /work

# Default stage: cargo test and cargo build for this plugin (pure-Rust dependencies).
FROM base AS test
WORKDIR /build
CMD ["bash"]
