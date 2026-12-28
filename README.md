# SLOV

**Write simple. Use less memory. Run fast.**

SLOV is an experimental statically typed, ahead-of-time compiled native language. The compiler is written in Rust, but SLOV has its own lexer, parser, type checker and x86-64 code generator. It does not transpile SLOV source into Rust.

## Stage 2 features
- Immutable bindings: `name = expression`
- Mutable bindings: `mut count = expression`
- Mutable-variable reassignment
- Inferred `i64`, `String` and `bool` types
- Integer arithmetic: `+`, `-`, `*`, `/`, `%`
- Comparisons: `==`, `!=`, `<`, `<=`, `>`, `>=`
- Parenthesized expressions and unary minus
- `print(expression)` for integers, strings and booleans
- Static type checking and runtime checked integer arithmetic

```slov
main {
    mut age = 24
    price = 100
    quantity = 5
    total = price * quantity
    print("SLOV stage 2")
    print(age)
    print(total)
    print(total > 100)
    age = age + 1
    print(age)
}
```

## Build and run
Requires Rust/Cargo, GCC or Clang, and Linux x86-64.

```sh
cargo build
cargo test
cargo run -- check examples/stage2.slov
cargo run -- build examples/stage2.slov -o stage2
./stage2
```

## Not implemented yet
Floating-point values, explicit type annotations, functions, control flow, arrays, heap strings, ownership/borrowing, standard library, ARM64 and direct object-file emission. The compiler emits GNU assembly and uses `cc` to assemble and link. This prototype is not yet memory-safe in the Rust-language sense.
