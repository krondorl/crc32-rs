<p align="center">
  <img width="180" src="assets/crc32-ts-logo.svg" alt="crc32-rs logo">
</p>
<br/>

# crc32-rs

Crc32 (cyclic redundancy check) in Rust.

## Overview

Rust implementation of the CRC-32 checksum algorithm. It provides a compact, dependency free API for computing CRC-32 values, with tests and examples included.

<img src="assets/tests.png" alt="cargo test screen">

## Tech Stack

🦀 Rust (2024 Edition)

## Dependencies

📦 No runtime dependencies.

## Features

- 🔬 Small, focused CRC-32 implementation in Rust
- 🧪 Unit tests

## Installing with `git` Dependency

Navigate to your project's root directory and open the `Cargo.toml` file. Under the `[dependencies]` section, add the library with its Git URL.

For the `crc32-rs` library, the entry would look like this:

```TOML
[dependencies]
crc32-rs = { git = "https://github.com/krondorl/crc32-rs.git" }
```

After saving the `Cargo.toml` file, Cargo will automatically fetch and build the library from the specified Git repository the next time you run a command like `cargo build` or `cargo run`.

## Usage

[Check example at one of the unit tests.](https://github.com/krondorl/crc32-rs/blob/main/src/lib.rs#L60-L65)

```Rust
fn hex_crc_for(s: &str) -> String {}
```

(The solution will be inside of this function, check the link above.)

## License

Please check the [`LICENSE`](LICENSE) file.

## Links

* [Wikipedia: Cyclic redundancy check](https://en.wikipedia.org/wiki/Cyclic_redundancy_check)
* [CRC32 Demystified](https://github.com/Michaelangel007/crc32)

## History

* 17th August, 2025: Rust port made based on crc32-ts, README, assets, CI workflow.