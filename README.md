# Multi-Target Compiler (MCC)

A from-scratch compiler for an ultra-dense hybrid systems/application language.
Compiles directly to **LLVM IR** (native) and **JVM bytecode** (.class).

## Build
```
cargo build --release
cargo test
```

## Usage
```
mcc run examples/hello.mc          # JIT / native
mcc build examples/hello.mc -o out # native binary
mcc jvm examples/hello.mc          # .class output
mcc repl                            # interactive REPL
```

## Stages
- **Stage 1** — Lexer, parser, AST, semantic analyzer, zero-bloat core
- **Stage 2** — std.math3d SIMD, pyimport CPython bridge, C ABI, volatile, asm
- **Stage 3** — Structs, classes, interfaces, generics, properties, exceptions
- **Stage 4** — JVM bytecode backend
- **Stage 5** — REPL + JIT hot-reloading
