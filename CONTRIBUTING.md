# Contributing

Review the [Hertz architecture](https://github.com/hertz-language/hertz/tree/main/docs) before changing public contracts. Preserve the CPython-independent runtime invariant. Add success, failure and protocol/security boundary tests. Do not claim support for an unimplemented wire transport.

Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, and `cargo test --workspace --all-features`.
