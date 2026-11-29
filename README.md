# Basic-Gain

A simple audio gain plugin in Rust.

## Overview

`Basic-Gain` is a Rust audio processing crate (`src/lib.rs`) paired with an `xtask` build/bundling helper crate (`xtask/`) and Cargo configuration in `.cargo/config.toml`[cite: 8].

## Project Structure

```text
Basic-Gain/
├── .cargo/
│   └── config.toml     # Cargo build/runner configuration
├── src/
│   └── lib.rs          # Core DSP / gain plugin implementation
├── xtask/
│   ├── Cargo.toml      # Build/packaging task dependencies
│   └── src/
│       └── main.rs     # xtask CLI entry point
├── Cargo.toml          # Main crate manifest
├── Cargo.lock          # Locked dependency versions
└── README.md
