# SLOV

**Write simple. Use less memory. Run fast.**

SLOV is an experimental general-purpose native programming language. This repository contains an early Rust-based compiler prototype targeting Linux x86-64.

## Current prototype

The current parser supports a small `main` block and `print` calls with string literals. The compiler emits GNU x86-64 assembly and uses the system `cc` tool to assemble and link a native executable.

```slov
main {
    print("Hello from SLOV")
}
```

## Build

Requires Rust (Cargo) and a C toolchain providing `cc`.

```sh
cargo build
cargo test
cargo run -- check examples/hello.slov
cargo run -- build examples/hello.slov -o hello
./hello
```

## Status and limitations

This is an early prototype, not a complete or memory-safe implementation of the planned language. Variables, expressions, type checking, ownership, borrowing, automatic memory placement, checked arithmetic, ARM64, and non-Linux targets are not implemented yet. See `docs/specification-v0.1.md` for the design direction.
