# AGENTS.md

## Build, Lint, and Test Commands

- **Build:**  
  `cargo build`

- **Lint:**  
  `cargo clippy --all-targets --all-features -- -D warnings`

- **Format:**  
  `cargo fmt --all`

- **Run all tests:**  
  `cargo test`

- **Run a single test:**  
  `cargo test <test_name>`

## Code Style Guidelines

- **Imports:**  
  Use explicit `use` statements. Group standard, external, and local imports separately.

- **Formatting:**  
  Always run `cargo fmt`. Hard wrap at 100 chars.

- **Types:**  
  Prefer explicit types. Use `Result<T, E>` for fallible functions.

- **Naming Conventions:**  
  - Functions, variables: `snake_case`
  - Structs, Enums: `CamelCase`
  - Constants, statics: `SCREAMING_SNAKE_CASE`

- **Error Handling:**  
  Use `Result` and `?` for error propagation. Avoid panics except in tests or unrecoverable situations.

- **Testing:**  
  Place tests in `tests/` or in `mod tests` with `#[cfg(test)]`. Use descriptive test names.

- **Documentation:**  
  Use `///` for public APIs. Document arguments and return values.

- **Other:**  
  Avoid unsafe code unless necessary. Prefer iterators over indexing.

---

If any Cursor or Copilot rules are added later, include them here. If project structure changes, update build/lint/test instructions accordingly.
