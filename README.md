# 📊 allure_result_parser

A fast, reliable CLI tool for extracting the names of failed or broken tests from Allure JSON result files. Perfect for CI/CD pipelines, reporting, or debugging test suites!

---

## ✨ Features

- **Scans a directory of JSON files** (such as Allure test results)
- **Extracts unique test names** where status is `"broken"` or `"failed"`
- **Outputs the list** to a file and prints a summary to the console
- **Blazing fast** and lightweight (written in Rust)

---

## 🚀 Quick Start

### 1. Build the Application

For the best performance, build in release mode:
```sh
cargo build --release
```

The binary will be located at:
```
target/release/allure_result_parser
```

### 2. Usage

Run the application with:
```sh
./target/release/allure_result_parser <absolute_directory_path> <output_file_path>
```

- `<absolute_directory_path>`: Absolute path to the folder containing Allure JSON result files
- `<output_file_path>`: File where the unique failed/broken test names will be written

#### Example
```sh
./target/release/allure_result_parser /home/user/allure-results failed_tests.txt
```

---

## 📝 Output
- Prints the number of JSON files found and the unique failed/broken test names to the console
- Writes all unique names (one per line) to the specified output file

---

## 💡 How It Works

- Iterates over all `.json` files in the specified directory
- For each file, checks if `status` is `"broken"` or `"failed"`
- If so, extracts the `name` field and adds it to a set of unique names
- Writes the set to the output file

---

## ⚙️ Advanced

### Lint, Format, and Test

- **Lint:**
  ```sh
  cargo clippy --all-targets --all-features -- -D warnings
  ```
- **Format:**
  ```sh
  cargo fmt --all
  ```
- **Run all tests:**
  ```sh
  cargo test
  ```

---

## 🧪 Example Allure JSON File
```json
{
  "status": "failed",
  "name": "test_should_return_error_on_invalid_input"
}
```

---

## 📦 Dependencies
- [serde](https://crates.io/crates/serde)
- [serde_json](https://crates.io/crates/serde_json)

---

## 📚 Code Style
See [AGENTS.md](AGENTS.md) for detailed guidelines.

---

## 📝 License
MIT or Apache-2.0

---

## 🙏 Contributions
Pull requests and issues are welcome! Feel free to fork and improve this tool.
