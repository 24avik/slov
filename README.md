<!--
  SLOV README
  Keep feature claims synchronized with the compiler implementation and docs/specification-v0.2.md.
-->

<p align="center">
  <img src="docs/assets/slov-logo.svg" alt="SLOV — Write simple. Use less memory. Run fast." width="520" style="max-width: min(100%, 520px); height: auto;">
</p>

<h1 align="center">SLOV</h1>

<p align="center">
  <strong>A small, experimental language exploring simple syntax and native compilation.</strong>
</p>

<p align="center">
  <a href="https://github.com/24avik/slov/actions/workflows/ci.yml"><img src="https://github.com/24avik/slov/actions/workflows/ci.yml/badge.svg" alt="SLOV compiler checks"></a>
  <img src="https://img.shields.io/badge/implementation-Rust-orange?logo=rust" alt="Compiler implementation: Rust">
  <img src="https://img.shields.io/badge/stage-0.1%20prototype-blue" alt="Prototype stage">
  <img src="https://img.shields.io/badge/backend-x86--64-lightgrey" alt="x86-64 backend">
</p>

<p align="center">
  <em>Write simple. Use less memory. Run fast.</em>
</p>

---

## About

**SLOV is a general-purpose programming language project.** The goal is to explore a language with approachable syntax, static types, native executable output and predictable resource usage.

The compiler is implemented in **Rust**, but SLOV is **not a Rust wrapper or Rust-to-Rust transpiler**. It has its own source syntax, lexer, parser, type checker and code-generation stage. The current prototype translates the supported SLOV program into x86-64 GNU assembly, then invokes the system C toolchain to assemble and link it.

SLOV is at an early stage. Its current implementation is intentionally much smaller than the long-term language design. The project does not yet provide Rust-style ownership or memory-safety guarantees.

## Project status

| Area | Current status |
| :--- | :---: |
| Language direction | General-purpose, statically typed |
| Compiler implementation | Rust |
| Compilation model | Ahead-of-time (AOT) |
| Current code-generation target | x86-64 Linux |
| Current output path | GNU assembly → system `cc` linker |
| Implemented types | `i64`, `String` literals, `bool` |
| Implemented statements | Bindings, reassignment, `print` |
| Implemented expressions | Literals, variables, unary minus, arithmetic, comparisons |
| Memory model | Not implemented yet |
| Ownership and borrowing | Planned; not implemented |
| ARM64 / Windows / macOS | Not implemented |

> **Honest status:** this is a learning and engineering prototype, not a production-ready language or compiler. Performance, safety and portability claims require implementation and repeatable tests.

## What works today

The current compiler prototype supports:

| Feature | Syntax / behaviour | Status |
| :--- | :--- | :---: |
| Program entry | `main { ... }` | Implemented |
| Immutable binding | `value = 42` | Implemented |
| Mutable binding | `mut count = 0` | Implemented |
| Mutable reassignment | `count = count + 1` | Implemented |
| Type inference | Inferred from initializer | Implemented |
| Integer type | Signed 64-bit integer (`i64`) | Implemented |
| String values | String literals in read-only executable data | Implemented |
| Boolean values | `true` and `false` | Implemented |
| Arithmetic | `+`, `-`, `*`, `/`, `%` on integers | Implemented |
| Comparisons | Integer comparisons and boolean equality | Implemented |
| Grouping | Parenthesized expressions | Implemented |
| Output | `print(expression)` | Implemented |
| Static checks | Unknown names and invalid operand types | Basic implementation |
| Checked arithmetic | Runtime overflow and division-by-zero paths | Basic implementation |
| Functions, loops and branches | — | Not implemented |
| Ownership / borrowing | — | Not implemented |

### Example

```slov
main {
    name = "SLOV"
    mut age = 24

    base_price = 100
    quantity = 5
    total = base_price * quantity

    print("Hello from SLOV")
    print(name)
    print(age)
    print(total)
    print(total > 100)

    age = age + 1
    print(age)
}
```

Expected output:

```text
Hello from SLOV
SLOV
24
500
true
25
```

Run the example from the repository root:

```sh
cargo run -- check examples/stage2.slov
cargo run -- build examples/stage2.slov -o stage2
./stage2
```

## Language basics

### Bindings

Bindings are immutable by default. Use `mut` when a value must be reassigned.

```slov
language = "SLOV"
mut version = 1

version = version + 1
print(language)
print(version)
```

A binding's type is inferred from its initializer. Reassignment must preserve that type. Assigning to an immutable binding is rejected by the type checker.

### Types

| SLOV type | Current representation | Availability |
| :--- | :--- | :---: |
| `i64` | Signed 64-bit integer | Implemented |
| `String` | Static string literal | Literal-only support |
| `bool` | Boolean value | Implemented |
| Floating point | — | Planned |
| Arrays / collections | — | Planned |
| User-defined types | — | Planned |

### Operators

| Category | Operators | Current rules |
| :--- | :--- | :--- |
| Arithmetic | `+` `-` `*` `/` `%` | Integer operands |
| Equality | `==` `!=` | Matching integer or boolean operands |
| Ordering | `<` `<=` `>` `>=` | Integer operands |
| Unary | `-` | Integer negation |

Integer overflow and division by zero take a runtime error path in the current x86-64 code generator. String concatenation and string equality are not implemented.

## Install prerequisites

The current native build path is intended for **Linux x86-64**.

| Requirement | Purpose |
| :--- | :--- |
| Rust stable toolchain | Build the SLOV compiler |
| Cargo | Dependency and build manager |
| GCC or Clang providing `cc` | Assemble and link generated GNU assembly |
| Git | Clone and contribute to the repository |

Install Rust using the official instructions at [rust-lang.org/tools/install](https://www.rust-lang.org/tools/install). Install GCC or Clang using your Linux distribution's package manager.

## Build from source

Clone the repository:

```sh
git clone https://github.com/24avik/slov.git
cd slov
```

Build the compiler:

```sh
cargo build
```

Run the test suite:

```sh
cargo test
```

Check a SLOV source file without producing an executable:

```sh
cargo run -- check examples/stage2.slov
```

Compile a native executable:

```sh
cargo run -- build examples/stage2.slov -o stage2
```

Run it:

```sh
./stage2
```

### Command reference

| Command | Description |
| :--- | :--- |
| `cargo build` | Build the SLOV compiler |
| `cargo test` | Run compiler unit tests |
| `cargo run -- check FILE.slov` | Lex, parse and type-check a source file |
| `cargo run -- build FILE.slov` | Compile a source file to a native executable |
| `cargo run -- build FILE.slov -o NAME` | Choose the executable output path |

The compiler currently depends on the host `cc` command and GNU-compatible x86-64 assembly support. Cross-compilation and non-Linux targets are not available yet.

## How the compiler works

The current implementation follows this simplified pipeline:

```text
SLOV source file
       |
       v
     Lexer
       |
       v
     Parser
       |
       v
  Syntax tree (AST)
       |
       v
   Type checker
       |
       v
 x86-64 assembly emitter
       |
       v
  GCC / Clang (cc)
       |
       v
 Native executable
```

| Compiler component | Responsibility |
| :--- | :--- |
| `src/lexer.rs` | Converts source characters into tokens |
| `src/parser.rs` | Parses tokens into program and expression structures |
| `src/types.rs` | Infers basic types and checks bindings and expressions |
| `src/codegen.rs` | Emits x86-64 GNU assembly |
| `src/main.rs` | Implements the command-line interface and invokes `cc` |

The backend currently emits assembly text. It does **not** yet contain a complete machine-code encoder, object-file writer, register allocator or independent linker.

## Repository layout

```text
slov/
├── .github/
│   └── workflows/
│       └── ci.yml
├── docs/
│   ├── assets/
│   │   └── slov-logo.svg
│   └── specification-v0.2.md
├── examples/
│   └── stage2.slov
├── src/
│   ├── codegen.rs
│   ├── lexer.rs
│   ├── main.rs
│   ├── parser.rs
│   └── types.rs
├── tests/
├── Cargo.toml
└── README.md
```

## Design principles

These are project goals, not claims that the current prototype already provides them.

1. **Simple syntax** — make common programming tasks readable without unnecessary punctuation.
2. **Static typing** — catch type errors before native code is produced.
3. **Native compilation** — produce platform-native executables rather than requiring a virtual machine.
4. **Predictable resource use** — make allocation and memory costs understandable and controllable.
5. **Memory safety by design** — develop an ownership and borrowing model before claiming safe memory management.
6. **Explicit escape hatches** — reserve unsafe operations for clearly marked `unsafe` regions if and when the feature is implemented.

## Stage 3 design

The next language stage is specified in [Stage 3 design](docs/stage3-design.md). It defines the planned function, lexical-scope, conditional and loop semantics. These features are not yet implemented; the compiler continues to accept only the documented Stage 2 subset.

## Planned language direction

| Area | Long-term direction | Current status |
| :--- | :--- | :---: |
| Functions and return values | Simple function declarations and calls | Not implemented |
| Control flow | `if`, `else`, loops and pattern matching | Not implemented |
| Type system | Explicit annotations, inference, structs and enums | Partial; basic inference only |
| Memory model | Ownership, borrowing and deterministic destruction | Not implemented |
| Allocation | Compiler-directed stack / heap placement where valid | Not implemented |
| Unsafe operations | Explicit `unsafe` blocks | Not implemented |
| Targets | x86-64 and ARM64; Linux, Windows and macOS | Linux x86-64 prototype only |
| Backend | Independent target-specific code generation | GNU assembly emitter only |
| Standard library | I/O, collections, strings, filesystem, networking and more | Not implemented |

## Documentation

| Document | Description |
| :--- | :--- |
| [Language specification draft 0.2](docs/specification-v0.2.md) | Current implemented syntax, types, operators and limitations |
| [Stage 2 example](examples/stage2.slov) | Small program using current features |
| [Compiler source](src/) | Lexer, parser, type checker and code generator |
| [CI workflow](.github/workflows/ci.yml) | Automated build and test commands |

The specification is a draft and must be updated whenever language behaviour changes.

## Tests and continuous integration

The GitHub Actions workflow is configured to run on pushes to `main` and pull requests targeting `main`. It attempts to:

1. Install the Rust stable toolchain.
2. Build the compiler.
3. Run unit tests.
4. Check the Stage 2 example.
5. Build and execute the native example.

A workflow file being present does not itself prove that a run passed. Check the [Actions tab](https://github.com/24avik/slov/actions) for the latest result.

## Security

The compiler forbids unsafe Rust in its own crate, and the build workflow uses read-only repository permissions. Temporary assembly files are created exclusively with restrictive permissions on Unix systems and removed after the native toolchain runs. These measures harden the compiler process; they do not make generated programs memory-safe.

See [SECURITY.md](SECURITY.md) for private vulnerability reporting and the current security scope.

## Contributing

Contributions, issue reports and design discussions are welcome.

Before submitting a change:

1. Keep the implementation consistent with the documented language behaviour.
2. Add or update tests for changed lexer, parser, type-checker or code-generation behaviour.
3. Update the specification and examples when syntax or semantics change.
4. Run `cargo fmt --check`, `cargo test` and `cargo build`.
5. Explain target-platform assumptions and any generated assembly changes in the pull request.

For major language changes, open an issue or discussion first so the syntax and semantics can be reviewed before implementation.

## Current limitations and safety note

SLOV is experimental. The current prototype does not implement ownership, borrowing, lifetime checking, heap allocation, deterministic destruction, concurrency safety or a complete standard library. It must not be used as evidence that arbitrary SLOV programs are memory-safe.

The current compiler targets Linux x86-64 and relies on a system C toolchain. Other architectures and operating systems require additional backend and ABI work.

## License

The Cargo package metadata currently declares MIT. A repository-level license file should be added before redistributing the project as an officially licensed release.

---

<p align="center">
  <strong>SLOV</strong><br>
  <em>Write simple. Use less memory. Run fast.</em>
</p>
