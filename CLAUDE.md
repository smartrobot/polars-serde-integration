# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust project demonstrating Polars DataFrame to struct conversion using Arrow serialization. The project provides utilities for converting Polars DataFrames into typed Rust structs using the `arrow2_convert` crate.

## Common Commands

**Build the project:**
```bash
cargo build
```

**Run tests:**
```bash
cargo test
```

**Run a specific test:**
```bash
cargo test test_name
```

**Run the main example:**
```bash
cargo run
```

## Architecture

The codebase is structured as follows:

- **`src/lib.rs`**: Core library containing the `dataframe_to_rows` function that converts Polars DataFrames to typed structs using Arrow serialization. Includes error handling with custom `ConvertError` type.

- **`src/main.rs`**: Example usage of Polars DataFrame creation (currently incomplete/experimental).

- **`tests/df_rows.rs`**: Integration test demonstrating DataFrame to struct conversion with the `MyRow` struct example.

## Key Dependencies

- **polars**: DataFrame library with lazy evaluation features
- **arrow2_convert**: Provides Arrow serialization/deserialization derives
- **serde_arrow**: Additional Arrow-serde integration
- **thiserror**: Error handling macros

## Important Notes

- DataFrames must be rechunked to single chunks before conversion for consistent Arrow export
- Structs must derive `ArrowField`, `ArrowSerialize`, and `ArrowDeserialize` from `arrow2_convert_derive`
- Column order and names in DataFrames must match struct field order and names