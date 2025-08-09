use polars::prelude::*;
use serde::{Deserialize, Serialize};
use serde_arrow::{from_record_batch, to_record_batch};
use df_interchange::{Interchange};
use arrow::record_batch::RecordBatch;
use serde::de::DeserializeOwned;
use serde_arrow::schema::{SchemaLike, TracingOptions};
use arrow::datatypes::FieldRef;



//Macros!



//Row Conversion!
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Item {
    a: f32,
    b: i32,
}


// ---------- DF -> Vec<T> ----------
pub fn dataframe_to_structs<T>(mut df: DataFrame) -> Result<Vec<T>, Box<dyn std::error::Error>>
where
    T: DeserializeOwned,
{
    // make columns single-chunk so we typically get one RecordBatch
    df.as_single_chunk();

    // DF -> Vec<RecordBatch> (zero-copy)
    let batches: Vec<RecordBatch> = Interchange::from_polars_0_50(df)?.to_arrow_55()?;

    // Pre-size result
    let total_rows: usize = batches.iter().map(|b| b.num_rows()).sum();
    let mut out = Vec::with_capacity(total_rows);

    // Deserialize each batch and append
    for batch in &batches {
        let mut part: Vec<T> = from_record_batch(batch)?;
        out.append(&mut part);
    }
    Ok(out)
}


// ---------- Vec<T> -> DataFrame ----------
pub fn structs_to_dataframe<T>(rows: &Vec<T>) -> Result<DataFrame, Box<dyn std::error::Error>>
where
    T: Serialize + for<'de> serde::Deserialize<'de>,
{
    // 1) derive Arrow fields (schema) from T
    let fields: Vec<FieldRef> = Vec::<FieldRef>::from_type::<T>(TracingOptions::default())?;

    // 2) serialize rows -> one Arrow RecordBatch (serde_arrow only)
    let rb: RecordBatch = to_record_batch(&fields, rows)?;

    // 3) Arrow RecordBatch -> Polars DataFrame (df-interchange, zero-copy bridge)
    let df: DataFrame = Interchange::from_arrow_55(vec![rb])?.to_polars_0_50()?;
    Ok(df)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {

    println!("=== Polars → Serde Structs (Using serde_arrow properly) ===\n");

    // Example 1: Standard serde structs from DataFrame
    println!("Example 1: Numeric DataFrame");
    let df1 = df!(
        "a" => [1.0, 2.0, 3.0, 4.0],
        "b" => [10i64, 20i64, 30i64, 40i64]
    )?;

    let items: Vec<Item> = dataframe_to_structs(df1)?;
    println!("{:?}", items);

    let df2 = structs_to_dataframe(&items)?;
    println!("{:?}", df2);

    println!("DONE!");
    Ok(())
}
