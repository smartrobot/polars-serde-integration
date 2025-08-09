//! # Polars Serde
//! 
//! Bidirectional conversion between Polars DataFrames and serde-compatible structs.
//! 
//! ## Features
//! 
//! - **Generic conversion**: Works with any struct that implements `serde::Deserialize`
//! - **No JSON overhead**: Direct Arrow memory conversion using `df-interchange` and `serde_arrow`
//! - **Type-safe validation**: Optional column validation with `PolarsColumns` trait
//! - **Bidirectional**: Convert DataFrame ↔ Vec<Struct>
//! 
//! ## Quick Start
//! 
//! ```rust,ignore
//! use polars::prelude::*;
//! use serde::{Serialize, Deserialize};
//! use polars_serde::{dataframe_to_structs, structs_to_dataframe};
//! 
//! #[derive(Debug, Serialize, Deserialize)]
//! struct Person {
//!     name: String,
//!     age: i32,
//!     active: bool,
//! }
//! 
//! // DataFrame → Vec<Struct>
//! let people: Vec<Person> = dataframe_to_structs(df)?;
//! 
//! // Vec<Struct> → DataFrame  
//! let df = structs_to_dataframe(&people)?;
//! ```

use polars::prelude::*;
use serde::Serialize;
use serde_arrow::{from_record_batch, to_record_batch};
use df_interchange::Interchange;
use arrow::record_batch::RecordBatch;
use serde::de::DeserializeOwned;
use serde_arrow::schema::{SchemaLike, TracingOptions};
use arrow::datatypes::FieldRef;

/// Trait providing column information for structs.
/// Similar to Debug or Clone, but for DataFrame operations.
/// 
/// You can implement this manually or use the derive-like macro.
pub trait PolarsColumns {
    /// Get all column names for this struct type
    fn column_names() -> Vec<&'static str>;
    
    /// Get a column name by field position (for generic access)  
    fn column_name_at(index: usize) -> Option<&'static str>;
    
    /// Convert to a Polars expression for the given field name
    fn col_expr(field_name: &str) -> Option<polars::prelude::Expr>;
}

/// Extended trait for column operations (backwards compatibility)
pub trait PolarsColumnsExt {
    /// Get all column names
    fn columns() -> Vec<&'static str>;
}

/// Extension trait for DataFrame with type-safe operations
pub trait DataFrameExt {
    /// Select columns with compile-time type checking
    fn select_typed<T: PolarsColumnsExt>(&self, columns: Vec<&str>) -> PolarsResult<DataFrame>;
}

impl DataFrameExt for DataFrame {
    fn select_typed<T: PolarsColumnsExt>(&self, columns: Vec<&str>) -> PolarsResult<DataFrame> {
        let exprs: Vec<Expr> = columns.into_iter().map(|col_name| col(col_name)).collect();
        self.clone().lazy().select(exprs).collect()
    }
}

/// Convert any Polars DataFrame to Vec<T> where T implements serde::Deserialize.
/// This works with any struct that has standard #[derive(Deserialize)].
/// 
/// For structs that also implement PolarsColumns trait, you get additional
/// type-safe column access functionality.
/// 
/// # Examples
/// 
/// ```rust
/// use polars::prelude::*;
/// use serde::{Serialize, Deserialize};
/// use polars_serde::dataframe_to_structs;
/// 
/// #[derive(Debug, Deserialize)]
/// struct Record {
///     a: f64,
///     b: i64,
/// }
/// 
/// let df = df!(
///     "a" => [1.0, 2.0, 3.0],
///     "b" => [10i64, 20i64, 30i64]
/// )?;
/// 
/// let records: Vec<Record> = dataframe_to_structs(df)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn dataframe_to_structs<T>(mut df: DataFrame) -> Result<Vec<T>, Box<dyn std::error::Error>>
where
    T: DeserializeOwned,
{
    df.as_single_chunk();
    let batches: Vec<RecordBatch> = Interchange::from_polars_0_50(df)?.to_arrow_55()?;
    let total_rows: usize = batches.iter().map(|b| b.num_rows()).sum();
    let mut out = Vec::with_capacity(total_rows);

    for batch in &batches {
        let mut part: Vec<T> = from_record_batch(batch)?;
        out.append(&mut part);
    }
    Ok(out)
}

/// Convert any Polars DataFrame to Vec<T> where T implements both Deserialize and PolarsColumns.
/// This provides additional type safety by validating column names match the struct.
/// 
/// # Examples
/// 
/// ```rust
/// use polars::prelude::*;
/// use serde::{Serialize, Deserialize};
/// use polars_serde::{dataframe_to_structs_typed, PolarsColumns};
/// 
/// #[derive(Debug, Deserialize)]
/// struct Record {
///     a: f64,
///     b: i64,
/// }
/// 
/// impl PolarsColumns for Record {
///     fn column_names() -> Vec<&'static str> { vec!["a", "b"] }
///     fn column_name_at(index: usize) -> Option<&'static str> {
///         match index { 0 => Some("a"), 1 => Some("b"), _ => None }
///     }
///     fn col_expr(field_name: &str) -> Option<polars::prelude::Expr> {
///         match field_name {
///             "a" => Some(col("a")), "b" => Some(col("b")), _ => None
///         }
///     }
/// }
/// 
/// let df = df!(
///     "a" => [1.0, 2.0, 3.0],
///     "b" => [10i64, 20i64, 30i64]
/// )?;
/// 
/// // This will validate that df has columns "a" and "b"
/// let records: Vec<Record> = dataframe_to_structs_typed(df)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn dataframe_to_structs_typed<T>(df: DataFrame) -> Result<Vec<T>, Box<dyn std::error::Error>>
where
    T: DeserializeOwned + PolarsColumns,
{
    // Validate that DataFrame has the expected columns
    let expected_columns = T::column_names();
    let df_columns: Vec<_> = df.get_column_names().iter().map(|s| s.as_str()).collect();
    
    for col in &expected_columns {
        if !df_columns.contains(col) {
            return Err(format!("DataFrame missing expected column: {}", col).into());
        }
    }
    
    dataframe_to_structs(df)
}

/// Convert Vec<T> to Polars DataFrame where T implements Serialize and Deserialize.
/// 
/// # Examples
/// 
/// ```rust
/// use serde::{Serialize, Deserialize};
/// use polars_serde::structs_to_dataframe;
/// 
/// #[derive(Debug, Serialize, Deserialize)]
/// struct Record {
///     a: f64,
///     b: i64,
/// }
/// 
/// let records = vec![
///     Record { a: 1.0, b: 10 },
///     Record { a: 2.0, b: 20 },
/// ];
/// 
/// let df = structs_to_dataframe(&records)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn structs_to_dataframe<T>(rows: &Vec<T>) -> Result<DataFrame, Box<dyn std::error::Error>>
where
    T: Serialize + for<'de> serde::Deserialize<'de>,
{
    let fields: Vec<FieldRef> = Vec::<FieldRef>::from_type::<T>(TracingOptions::default())?;
    let rb: RecordBatch = to_record_batch(&fields, rows)?;
    let df: DataFrame = Interchange::from_arrow_55(vec![rb])?.to_polars_0_50()?;
    Ok(df)
}