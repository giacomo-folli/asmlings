<div align="center">

<h1>
  <img src="https://giacomo-folli.github.io/asmlings-web/logo.svg" alt="ASMLings logo" height="64" style="vertical-align: middle;">
  ASMLings
</h1>

### Learn 8086 Assembly Through Interactive Exercises

A `rustlings`-inspired learning environment where you write assembly,
run it instantly, and see if you understand what the CPU does.

[![Crates.io](https://img.shields.io/crates/v/asmlings.svg)](https://crates.io/crates/asmlings)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

</div>

<div align="center">

<img src="demo.gif" width="500px" style="border-radius: 4px;">

</div>

ASMLings provides a sandboxed feedback loop powered by a Rust-based 16-bit x86 emulator. You just write code, save the file and instantly check the results.

> Inspired by the `rustlings` project


## Why ASMLings?

Learning assembly is difficult because the feedback loop is slow:

1. Write assembly
2. Assemble it
3. Run it
4. Debug what happened

ASMLings makes it interactive: `write code → save → instant feedback`

Each exercise teaches one concept through small, testable programs.


## Installation

### Using cargo-binstall (fast, no compilation)

```bash
cargo install cargo-binstall
cargo binstall asmlings
```

### Using Cargo (with compilation step)

```bash
cargo install asmlings
```

### Manual Download

Download binaries from the [GitHub Releases page](https://github.com/giacomo-folli/asmlings/releases)

### System Dependency

You must also have the **NASM** assembler installed, as Asmlings uses it under the hood to compile your code before emulation.

* **macOS:** `brew install nasm`
* **Ubuntu/Debian:** `sudo apt install nasm`
* **Arch Linux:** `sudo pacman -S nasm`
* **Windows:** `winget install NASM`

### Troubleshooting Installation (Linux)

If `cargo install asmlings` fails with a linker error mentioning `__atomic_compare_exchange_16` or `undefined symbol`, your system needs the `libatomic` library to compile the underlying CPU emulator.

To fix this, run the installation with the atomic linker flag:

```bash
RUSTFLAGS="-Clink-arg=-latomic" cargo install asmlings

```

*If the compiler says `-latomic` cannot be found, install it via your package manager:*

* **Ubuntu/Debian:** `sudo apt install libatomic1`
* **Arch Linux:** `sudo pacman -S gcc-libs`
* **Fedora/RHEL:** `sudo dnf install libatomic`

---

## Quick Start

Getting started is as simple as running two commands. Navigate to a folder where you want to store your coursework, and run:

### 1. Initialize the Workspace

Extracts the exercise files and sets up your progress tracker.

```bash
asmlings init
```

* **Updating Exercises:** If you already have an `exercises/` directory and want to pull in new exercises from a new release without losing your progress or overwriting your changes, running `asmlings init` will automatically copy only the missing exercises.
* **Resetting Progress:** If you want to overwrite all exercises with fresh templates and reset your progress back to the beginning, run:
  ```bash
  asmlings init --force
  ```

### 2. Start Watch Mode

This launches a persistent watch loop. Leave this running in your terminal!

```bash
asmlings start

```

### 3. Solve the Exercises

Open the newly created `exercises/` folder in your favorite text editor. Asmlings will tell you which file to look at. Follow the instructions in the comments, fix the assembly code, and hit save.

Every time you save, Asmlings will automatically re-assemble and verify your code, providing instant terminal feedback.

*(Note: If you just want to run the current exercise once without watching for file changes, you can use `asmlings run`. To inspect the assembled machine code and label addresses with `ndisasm` or `objdump`, run `asmlings debug`.)*

### Watch Mode Controls

While `asmlings start` is running, you can use these keys in the terminal:

* `h` — Show a progressive hint for the current exercise (press again for more detail)
* `s` — Skip to the next exercise
* `b` — Go back to the previous exercise
* `q` — Quit watch mode

## How to use
Each exercise in the `exercises/` directory is a self-contained `.asm` file demonstrating standard 8086 instructions (e.g., `mov`, `add`, `push`, `pop`, `lodsb`).

New to 8086 assembly? Start with the [Quick Reference and Exercise Index](docs/quick_reference.md).

To complete an exercise, **satisfy all assertions / test cases**. Exercises are verified against programmatic test suites under the hood; once all assertions pass, Asmlings automatically advances you to the next exercise.

## Who is this for?
ASMLings is for:

- Rust developers wanting to understand what happens below the compiler
- Students learning computer architecture
- Programmers curious about assembly
- Anyone who enjoyed rustlings and wants a low-level challenge

## Contributing
Contributions are welcome! If you'd like to help build or improve Asmlings, check out our [Contributing Guide](CONTRIBUTING.md) for details on setting up your local development environment and troubleshooting common compilation issues.

## FAQ

**Is ASMLings a replacement for NASM?**\
No. ASMLings uses NASM internally but focuses on learning through exercises.

**Is this for beginners?**\
Yes. You only need basic programming knowledge.

**Why 8086?**\
8086 has a small instruction set and makes CPU fundamentals easier to understand.
