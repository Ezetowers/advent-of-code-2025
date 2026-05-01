# Advent of Code 2025 (Rust)

This repository follows a standard Advent of Code workflow and utilizes a `Makefile` wrapper around Rust's Cargo build system.

## Investigation & Workflow
*   **Highest-Value Sources:** `README.md` and `Makefile` define the execution flow.
*   **Dependencies:** Managed via `Cargo.toml`.

## Key Commands
*   **Overall Build:** Use `make build` or `cargo build --release` to compile all exercises.
*   **Testing/Verification:**
    *   To perform a general correctness check (without compiling): `cargo check`.
    *   To run a specific exercise: Use the `make run` target. The full command requires setting the Day and Exercise variables:
        *   Example: `DAY=17 EJ=2 make run`
    *   To run the minimal version of an exercise: `DAY=17 EJ=2 make run-minimal`.

## Conventions & Quirks
*   **Execution Focus:** Execution requires specifying the day (`DAY`) and exercise number (`EJ`) as environment variables when running the `make` targets.
*   **Rust Requirement:** Rust must be installed on the machine to use this repository.