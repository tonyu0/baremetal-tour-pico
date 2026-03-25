# Baremetal tour pico

## Overview

This is a bare-metal development project for the Raspberry Pi Pico (RP2040) using Rust.

## Setup

1. **Rust toolchain**
```bash
rustup target add thumbv6m-none-eabi
```
2. **Writing tool**
```bash
cargo install elf2uf2-rs
```

3. **Clone and Build this project**
```bash
cargo install --git https://github.com/baremetal-tour-pico.git
cargo run
```