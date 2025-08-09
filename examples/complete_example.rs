//! Complete example demonstrating polars-serde and polars-columns-derive
//! 
//! This example shows:
//! - DataFrame to Vec<Struct> conversion
//! - Vec<Struct> to DataFrame conversion  
//! - Type-safe column access with derive macro
//! - Both eager and lazy DataFrame operations

use polars::prelude::*;
use serde::{Deserialize, Serialize};
use polars_serde::{dataframe_to_structs, dataframe_to_structs_typed, structs_to_dataframe, DataFrameExt, PolarsColumnsExt, PolarsColumns};
use polars_cols::PolarsColumns;

// Example structs with the derive macro - just like Debug or Clone!
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, PolarsColumns)]
struct Item {
    a: f32,
    b: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, PolarsColumns)]
struct Person {
    name: String,
    age: i32,
    active: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Polars DataFrame with Type-Safe Column Selection ===\n");

    let df1 = df!(
        "a" => [1.0, 2.0, 3.0, 4.0],
        "b" => [10i64, 20i64, 30i64, 40i64]
    )?;

    let items: Vec<Item> = dataframe_to_structs(df1.clone())?;
    println!("Converted to structs: {:?}\n", items);

    println!("Type-safe column selection:");
    println!("Item::a = '{}'", Item::a);
    println!("Item::b = '{}'", Item::b);

    let selected_df = df1.clone().lazy()
        .select([
            Item::a_col(),
            Item::b_col().sum().alias("b_sum"),
        ])
        .collect()?;
    
    println!("Selected DataFrame:\n{}", selected_df);

    let all_columns = Item::columns();
    println!("All Item columns: {:?}", all_columns);

    let typed_select = df1.select_typed::<Item>(vec![Item::a])?;
    println!("Type-safe select result:\n{}", typed_select);

    // Test with different struct type to prove it's truly generic
    println!("\n=== Testing Generic Function with Different Struct ===");
    let df2 = df!(
        "name" => ["Alice", "Bob", "Charlie"],
        "age" => [25i32, 30i32, 35i32],
        "active" => [true, false, true]
    )?;
    
    let people: Vec<Person> = dataframe_to_structs(df2)?;
    println!("Generic conversion to Person structs: {:?}", people);

    // Demonstrate the trait-based approach
    println!("\n=== PolarsColumns Trait Usage (Like Debug/Clone) ===");
    println!("Item column names: {:?}", Item::column_names());
    println!("Person column names: {:?}", Person::column_names());
    
    println!("Item column at index 1: {:?}", Item::column_name_at(1));
    println!("Person column at index 0: {:?}", Person::column_name_at(0));
    
    // Type-safe conversion with validation
    println!("\n=== Type-Safe Conversion with Validation ===");
    let validated_items: Vec<Item> = dataframe_to_structs_typed(df1.clone())?;
    println!("Validated Item conversion: {:?}", validated_items.len());

    // Test the specific syntax - DataFrame.select() uses column names
    println!("\n=== Testing df.select([Item::a]) Syntax ===");
    let selected_df = df1.select([Item::a])?;  // Item::a is a &str
    println!("df.select([Item::a]):\n{}", selected_df);
    
    // For LazyFrame.select() you use expressions - NEW SYNTAX!
    let selected_lazy = df1.lazy().select([Item::expr.a()]).collect()?;
    println!("df.lazy().select([Item::expr.a()]):\n{}", selected_lazy);

    // Test complete roundtrip: DataFrame → Vec<Struct> → DataFrame
    println!("\n=== Complete Roundtrip Test ===");
    let original_items = validated_items.clone();
    println!("Original structs: {:?}", original_items);
    
    let reconstructed_df = structs_to_dataframe(&original_items)?;
    println!("Reconstructed DataFrame:\n{}", reconstructed_df);
    
    let roundtrip_items: Vec<Item> = dataframe_to_structs(reconstructed_df)?;
    println!("Roundtrip structs: {:?}", roundtrip_items);
    
    // Verify roundtrip worked
    if original_items == roundtrip_items {
        println!("✅ Perfect roundtrip: DataFrame → Vec<Item> → DataFrame → Vec<Item>");
    } else {
        println!("❌ Roundtrip failed!");
    }

    println!("\n=== Summary ===");
    println!("✅ #[derive(Serialize, Deserialize, PolarsColumns)] - Standard Rust conventions");
    println!("✅ dataframe_to_structs<T>() - Generic conversion works with ANY struct");
    println!("✅ structs_to_dataframe<T>() - Bidirectional conversion");
    println!("✅ Item::a and Item::expr.a() - Clean column access syntax");
    println!("✅ NO JSON - Direct Arrow memory conversion using serde_arrow");

    Ok(())
}