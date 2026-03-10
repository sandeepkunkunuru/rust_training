# Advanced Rust Training

Welcome to the Advanced Rust Training repository. This repository is designed to help you master the most unique and powerful features of the Rust programming language, focusing on systems programming, safety, and performance.

## Getting Started

Each week focuses on a specific set of advanced topics. The examples are structured as Cargo crates within a workspace.

To run an example, navigate to the `rust_training` directory and use:

```bash
cargo run -p <package_name>
```

For example, to run the Week 1 Ownership and Borrowing example:

```bash
cargo run -p ownership_and_borrowing
```

## Curriculum Overview

- **Week 1: Ownership & Memory**
    - `ownership_and_borrowing`: Deep dive into move semantics, borrowing rules, and the `Drop` trait.
    - `lifetimes_deep_dive`: Mastering explicit lifetime parameters and elision.
- **Week 2: Fearless Concurrency & Async**
    - `async_and_concurrency`: High-performance asynchronous tasks with `Tokio`, shared state with `Mutex`, and task racing.
- **Week 3: Metaprogramming & Macros**
    - `metaprogramming_and_macros`: Harnessing the power of declarative macros and const generics.
- **Week 4: Unsafe Rust & FFI (Coming Soon)**
    - Low-level memory control, C interop, and SIMD.
- **Week 5: Performance & Ecosystem (Coming Soon)**
    - Custom allocators, zero-cost abstractions, and benchmarking.

## Learning Goals

- Master the **Borrow Checker** to write memory-safe code without a garbage collector.
- Leverage **Fearless Concurrency** to build scalable and thread-safe systems.
- Use **Metaprogramming** to reduce boilerplate and create powerful DSLs.
- Explore **Unsafe Rust** when extreme performance or hardware access is required.

---

*Part of the Madhulatha-Sandeep Self-Learning Initiative.*
