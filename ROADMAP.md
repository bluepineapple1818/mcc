# Roadmap

## Stage 1 — Core + Modules ✅
- [x] EBNF grammar
- [x] Lexer (logos)
- [x] Recursive descent parser
- [x] AST
- [x] Semantic analyzer (import enforcement)
- [x] LLVM IR scalar codegen

## Stage 2 — Opt-in systems ✅
- [x] std.math3d (vec2/vec3/vec4/mat3/mat4/quat, swizzling)
- [x] pyimport CPython C-API bridge + NumPy marshaling
- [x] extern "C" ABI exports (.dll/.so)
- [x] volatile + inline asm
- [x] fixed-point math

## Stage 3 — OOP ✅
- [x] structs, classes, interfaces, traits
- [x] generics/templates
- [x] operator overloading
- [x] properties (get/set)
- [x] exceptions (checked/unchecked)
- [x] dual memory (manual + GC)

## Stage 4 — JVM backend ✅
- [x] .class emitter
- [x] Java interop

## Stage 5 — JIT + REPL ✅
- [x] Interactive REPL
- [x] JIT execution
- [x] Hot reload stub
