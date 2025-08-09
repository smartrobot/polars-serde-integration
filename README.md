# Polars Serde Integration

A Rust workspace providing seamless conversion between Polars DataFrames and serde-compatible structs with zero-copy Arrow memory operations.

## Overview

This workspace contains two complementary libraries:

- **`polars-serde`**: Core conversion functions for DataFrame ↔ Vec&lt;Struct&gt; operations
- **`polars-cols`**: Derive macro for type-safe column access helpers

## Features

✅ **Standard Rust conventions** - Uses `#[derive(Serialize, Deserialize)]` just like Debug/Clone  
✅ **Generic functions** - Works with ANY struct type that implements serde traits  
✅ **Zero-copy conversion** - Direct Arrow memory operations, NO JSON serialization  
✅ **Bidirectional** - Convert DataFrame → Vec&lt;Struct&gt; → DataFrame  
✅ **Type-safe column access** - Clean syntax like `Item::a` and `Item::expr.a()`  
✅ **Polars compatibility** - Works with both eager and lazy DataFrame operations  

## Quick Start

Add to your `Cargo.toml`:

```toml
[dependencies]
polars = "0.50"
serde = { version = "1.0", features = ["derive"] }
polars-serde = { path = "path/to/polars-serde" }
polars-cols = { path = "path/to/polars-cols" }
```

Basic usage:

```rust
use polars::prelude::*;
use serde::{Serialize, Deserialize};
use polars_serde::dataframe_to_structs;
use polars_cols::PolarsColumns;

#[derive(Debug, Serialize, Deserialize, PolarsColumns)]
struct Person {
    name: String,
    age: i32,
    active: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create DataFrame
    let df = df!(
        "name" => ["Alice", "Bob", "Charlie"],
        "age" => [25i32, 30i32, 35i32],
        "active" => [true, false, true]
    )?;
    
    // Convert to structs
    let people: Vec<Person> = dataframe_to_structs(df)?;
    println!("People: {:?}", people);
    
    Ok(())
}
```

## Type-Safe Column Access

The derive macro generates clean syntax for column operations:

```rust
#[derive(Debug, Serialize, Deserialize, PolarsColumns)]
struct Item {
    a: f64,
    b: i32,
}

// Column name constants
let col_a = Item::a;  // "a" as &str

// For eager DataFrame.select()
let selected = df.select([Item::a, Item::b])?;

// For lazy operations with expressions
let lazy_result = df.lazy()
    .select([
        Item::expr.a(),           // col("a")
        Item::expr.b().sum(),     // col("b").sum()
    ])
    .collect()?;
```

## API Reference

### Core Functions

#### `dataframe_to_structs<T>(df: DataFrame) -> Result<Vec<T>, Box<dyn std::error::Error>>`

Convert any Polars DataFrame to Vec&lt;T&gt; where T implements `DeserializeOwned`.

```rust
let records: Vec<MyStruct> = dataframe_to_structs(df)?;
```

#### `structs_to_dataframe<T>(rows: &Vec<T>) -> Result<DataFrame, Box<dyn std::error::Error>>`

Convert Vec&lt;T&gt; to Polars DataFrame where T implements `Serialize`.

```rust
let df = structs_to_dataframe(&records)?;
```

#### `dataframe_to_structs_typed<T>(df: DataFrame) -> Result<Vec<T>, Box<dyn std::error::Error>>`

Type-safe conversion with column validation for structs implementing `PolarsColumns`.

```rust
let validated: Vec<MyStruct> = dataframe_to_structs_typed(df)?;
```

### Generated Code

The `#[derive(PolarsColumns)]` macro generates:

```rust
impl Item {
    pub const a: &'static str = "a";
    pub const b: &'static str = "b";
    
    pub fn a_col() -> Expr { col("a") }
    pub fn b_col() -> Expr { col("b") }
    
    pub const expr: ExprForItem = ExprForItem;
}

impl ExprForItem {
    pub fn a(&self) -> Expr { col("a") }
    pub fn b(&self) -> Expr { col("b") }
}
```

## Complete Example

See `examples/complete_example.rs` for a comprehensive demonstration including:

- DataFrame to Vec&lt;Struct&gt; conversion
- Vec&lt;Struct&gt; to DataFrame conversion
- Type-safe column selection
- Roundtrip conversion validation
- Both eager and lazy operations

Run the example:

```bash
cd examples && cargo run --bin complete_example
```

## Technical Details

### Architecture

- **Direct Arrow conversion**: Uses `df-interchange` to bridge Polars ↔ standard Arrow types
- **Zero-copy operations**: `serde_arrow::from_record_batch()` avoids JSON serialization
- **Generic design**: Works with any struct implementing serde traits
- **Compile-time safety**: Column names validated at compile time with derive macro

### Performance

- **Memory efficient**: Direct Arrow memory operations without intermediate JSON
- **Batch processing**: Handles chunked DataFrames efficiently
- **Type safety**: Column validation happens at compile time when using derive macro

### Requirements

- Rust 2021 edition or later
- Polars 0.50+
- Serde 1.0+

## Workspace Structure

```
polars_examples/
├── Cargo.toml                    # Workspace root
├── README.md                     # This file
├── examples/
│   ├── Cargo.toml
│   └── complete_example.rs       # Comprehensive demo
├── polars-cols/
│   ├── Cargo.toml
│   └── src/lib.rs               # PolarsColumns derive macro
└── polars-serde/
    ├── Cargo.toml
    └── src/lib.rs               # Core conversion functions
```

## License

This project is licensed under either of

- Apache License, Version 2.0
- MIT License

at your option.