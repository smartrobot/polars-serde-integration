use polars::prelude::*;
use serde::{Deserialize, Serialize};
use polars_serde::{dataframe_to_structs, structs_to_dataframe, DataFrameExt, PolarsColumns, PolarsColumnsExt, dataframe_to_structs_typed};
use polars_cols::PolarsColumns;

#[derive(Debug, PartialEq, Serialize, Deserialize, PolarsColumns)]
struct TestStruct {
    name: String,
    age: i32,
    score: f64,
}

#[test]
fn test_column_constants() {
    assert_eq!(TestStruct::name, "name");
    assert_eq!(TestStruct::age, "age");
    assert_eq!(TestStruct::score, "score");
}

#[test]
fn test_columns_list() {
    let columns = TestStruct::columns();
    assert_eq!(columns, vec!["name", "age", "score"]);
}

#[test]
fn test_column_names_trait() {
    let column_names = TestStruct::column_names();
    assert_eq!(column_names, vec!["name", "age", "score"]);
    
    assert_eq!(TestStruct::column_name_at(0), Some("name"));
    assert_eq!(TestStruct::column_name_at(1), Some("age"));
    assert_eq!(TestStruct::column_name_at(2), Some("score"));
    assert_eq!(TestStruct::column_name_at(3), None);
}

#[test]
fn test_column_expressions() {
    let name_col = TestStruct::name_col();
    let age_col = TestStruct::age_col();
    let score_col = TestStruct::score_col();
    
    assert!(matches!(name_col, Expr::Column(_)));
    assert!(matches!(age_col, Expr::Column(_)));
    assert!(matches!(score_col, Expr::Column(_)));
}

#[test] 
fn test_expr_syntax() {
    // Test that the expr syntax compiles and works
    let df = df!(
        "name" => ["Alice", "Bob"],
        "age" => [25, 30],
        "score" => [85.5, 90.0]
    ).unwrap();
    
    let result = df.lazy()
        .select([TestStruct::expr.name()])
        .collect()
        .unwrap();
        
    assert_eq!(result.get_column_names(), vec!["name"]);
}

#[test]
fn test_type_safe_select() -> PolarsResult<()> {
    let df = df!(
        "name" => ["Alice", "Bob", "Charlie"],
        "age" => [25, 30, 35],
        "score" => [85.5, 90.0, 78.5]
    )?;
    
    let selected = df.select_typed::<TestStruct>(vec![TestStruct::name, TestStruct::score])?;
    
    assert_eq!(selected.get_column_names(), vec!["name", "score"]);
    assert_eq!(selected.height(), 3);
    
    Ok(())
}

#[test]
fn test_dataframe_to_structs() -> Result<(), Box<dyn std::error::Error>> {
    let df = df!(
        "name" => ["Alice", "Bob", "Charlie"],
        "age" => [25i32, 30i32, 35i32],
        "score" => [85.5, 90.0, 78.5]
    )?;
    
    let structs: Vec<TestStruct> = dataframe_to_structs(df)?;
    
    assert_eq!(structs.len(), 3);
    assert_eq!(structs[0].name, "Alice");
    assert_eq!(structs[0].age, 25);
    assert_eq!(structs[0].score, 85.5);
    
    Ok(())
}

#[test]
fn test_structs_to_dataframe() -> Result<(), Box<dyn std::error::Error>> {
    let structs = vec![
        TestStruct { name: "Alice".to_string(), age: 25, score: 85.5 },
        TestStruct { name: "Bob".to_string(), age: 30, score: 90.0 },
        TestStruct { name: "Charlie".to_string(), age: 35, score: 78.5 },
    ];
    
    let df = structs_to_dataframe(&structs)?;
    
    assert_eq!(df.height(), 3);
    assert_eq!(df.get_column_names(), vec!["name", "age", "score"]);
    
    Ok(())
}

#[test]
fn test_typed_conversion_with_validation() -> Result<(), Box<dyn std::error::Error>> {
    let df = df!(
        "name" => ["Alice", "Bob", "Charlie"],
        "age" => [25i32, 30i32, 35i32],
        "score" => [85.5, 90.0, 78.5]
    )?;
    
    let structs: Vec<TestStruct> = dataframe_to_structs_typed(df)?;
    
    assert_eq!(structs.len(), 3);
    assert_eq!(structs[0].name, "Alice");
    
    Ok(())
}

#[test]
fn test_typed_conversion_missing_column() -> Result<(), Box<dyn std::error::Error>> {
    let df = df!(
        "name" => ["Alice", "Bob"],
        "age" => [25i32, 30i32]
        // Missing "score" column
    )?;
    
    let result: Result<Vec<TestStruct>, _> = dataframe_to_structs_typed(df);
    assert!(result.is_err());
    
    let error_msg = result.unwrap_err().to_string();
    assert!(error_msg.contains("DataFrame missing expected column: score"));
    
    Ok(())
}

#[test]
fn test_full_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    let original_data = vec![
        TestStruct { name: "Alice".to_string(), age: 25, score: 85.5 },
        TestStruct { name: "Bob".to_string(), age: 30, score: 90.0 },
        TestStruct { name: "Charlie".to_string(), age: 35, score: 78.5 },
    ];
    
    // Vec<Struct> → DataFrame → Vec<Struct>
    let df = structs_to_dataframe(&original_data)?;
    let converted_back: Vec<TestStruct> = dataframe_to_structs(df)?;
    
    assert_eq!(converted_back, original_data);
    
    Ok(())
}

#[test]
fn test_select_with_expressions() -> PolarsResult<()> {
    let df = df!(
        "name" => ["Alice", "Bob", "Charlie"],
        "age" => [25, 30, 35],
        "score" => [85.5, 90.0, 78.5]
    )?;
    
    // Test eager DataFrame.select() with column names
    let selected_eager = df.select([TestStruct::name, TestStruct::age])?;
    assert_eq!(selected_eager.get_column_names(), vec!["name", "age"]);
    
    // Test lazy with expressions using _col() functions
    let selected_lazy = df.lazy()
        .select([
            TestStruct::name_col(),
            TestStruct::age_col().sum().alias("age_sum"),
        ])
        .collect()?;
        
    assert_eq!(selected_lazy.get_column_names(), vec!["name", "age_sum"]);
    
    Ok(())
}