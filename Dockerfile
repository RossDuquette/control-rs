FROM rust:1.93

RUN rustup component add rustfmt \
    && rustup component add clippy
