# Rust Advanced Training Plan

This curriculum focuses on the unique and advanced features of Rust that distinguish it from C++ and other systems languages.

## Week 1: The Core Unique Advantage - Ownership & Memory
- **Ownership & Borrowing Mastery:** Deep dive into the borrow checker, Move semantics, and the Copy vs. Clone traits.
- **Advanced Lifetimes:** Multiple lifetime parameters, Lifetime Elision, Anonymous lifetimes, and Subtyping.
- **Interior Mutability:** `Cell`, `RefCell`, `OnceCell`, and `LazyLock`.
- **Smart Pointers:** `Box`, `Rc`, `Arc`, `Weak`, and building custom smart pointers using `Deref` and `Drop`.

## Week 2: Fearless Concurrency & Async
- **Sync & Send Traits:** The foundation of thread safety.
- **Concurrency Primitives:** `Mutex`, `RwLock`, `Atomics`, and `Channels` (mpsc, crossbeam).
- **Async/Await Deep Dive:**
    - The `Future` trait and custom pollers.
    - `Pin` & `Unpin`: Why they exist and how to use them.
    - Runtimes: `Tokio` vs. `io_uring` (monoio/glommio).
    - `Select!`, `Join!`, and cancellation patterns.

## Week 3: Metaprogramming & Generics
- **Declarative Macros:** `macro_rules!` for DSLs.
- **Procedural Macros:**
    - `Derive` macros for automatic trait implementation.
    - `Attribute` macros for code transformation.
    - `Function-like` macros.
- **Advanced Generics:**
    - Generic Associated Types (GATs).
    - Const Generics for compile-time array sizing and logic.
    - Blanket implementations and specialization.

## Week 4: Unsafe Rust & Systems Programming
- **Unsafe Rust:** Raw pointers, `unsafe` blocks, and when they are actually necessary.
- **FFI (Foreign Function Interface):** Calling C/C++ from Rust (and vice-versa).
- **Memory Layout:** `repr(C)`, `repr(transparent)`, and manual memory management.
- **SIMD (Single Instruction, Multiple Data):** `std::arch` and `packed_simd` for high-performance math.

## Week 5: Performance & Ecosystem
- **Custom Allocators:** Writing a custom allocator for specific workloads (e.g., Arena allocation).
- **Zero-Cost Abstractions:** Analyzing assembly output to verify Rust's optimization.
- **Cargo Workspaces:** Managing large-scale monorepos.
- **Advanced Testing:** Property-based testing (`proptest`) and Fuzzing (`cargo-fuzz`).

## Capstone Project Ideas
- **High-Performance Graph Engine:** Implement a CSR-based graph using the patterns from `samyama-graph`.
- **Async Network Proxy:** A high-throughput, non-blocking TCP/UDP proxy using `Tokio`.
- **Procedural Macro Library:** A library that generates serialization or validation code at compile time.
