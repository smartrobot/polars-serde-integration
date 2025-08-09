//! # Polars Columns Derive
//! 
//! This crate provides the `PolarsColumns` derive macro for generating column access helpers
//! for Polars DataFrames.
//! 
//! ## Usage
//! 
//! Add `polars-columns-derive` to your dependencies and use with serde:
//! 
//! ```rust,ignore
//! use serde::{Serialize, Deserialize};
//! use polars_columns_derive::PolarsColumns;
//! 
//! #[derive(Debug, Serialize, Deserialize, PolarsColumns)]
//! struct MyStruct {
//!     name: String,
//!     age: i32,
//!     active: bool,
//! }
//! 
//! // Now you can use:
//! // MyStruct::name           // "name" as &str for DataFrame.select()
//! // MyStruct::expr.name()    // col("name") for LazyFrame.select()
//! ```

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

/// Derive macro for generating Polars column access helpers.
/// 
/// This macro generates:
/// - `StructName::field_name` constants for column names
/// - `StructName::expr.field_name()` methods for column expressions
/// - Implementations of `PolarsColumns` and `PolarsColumnsExt` traits
#[proc_macro_derive(PolarsColumns)]
pub fn polars_columns_derive(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = input.ident;
    
    let fields = match input.data {
        Data::Struct(data_struct) => match data_struct.fields {
            Fields::Named(fields_named) => fields_named.named,
            _ => panic!("PolarsColumns only supports structs with named fields"),
        },
        _ => panic!("PolarsColumns only supports structs"),
    };

    let field_names: Vec<_> = fields.iter().map(|f| &f.ident).collect();
    let field_name_strs: Vec<_> = field_names.iter().map(|f| f.as_ref().unwrap().to_string()).collect();
    
    let const_impls = fields.iter().map(|f| {
        let field_name = &f.ident;
        let field_name_str = field_name.as_ref().unwrap().to_string();
        quote! {
            pub const #field_name: &'static str = #field_name_str;
        }
    });

    // Generate associated functions with :: syntax 
    let col_func_impls = fields.iter().map(|f| {
        let field_name = &f.ident;
        let func_name = syn::Ident::new(&format!("{}_col", field_name.as_ref().unwrap()), proc_macro2::Span::call_site());
        let field_name_str = field_name.as_ref().unwrap().to_string();
        quote! {
            pub fn #func_name() -> polars::prelude::Expr {
                polars::prelude::col(#field_name_str)
            }
        }
    });

    let expanded = quote! {
        impl #name {
            #(#const_impls)*
            #(#col_func_impls)*
        }
        
        paste::paste! {
            // Generate a helper struct for column expressions  
            pub struct [<ExprFor #name>];
            
            impl [<ExprFor #name>] {
                #(
                    pub fn #field_names(&self) -> polars::prelude::Expr {
                        polars::prelude::col(#field_name_strs)
                    }
                )*
            }
            
            impl #name {
                pub const expr: [<ExprFor #name>] = [<ExprFor #name>];
            }
        }
        
        impl polars_serde::PolarsColumnsExt for #name {
            fn columns() -> Vec<&'static str> {
                vec![#(#field_name_strs),*]
            }
        }

        impl polars_serde::PolarsColumns for #name {
            fn column_names() -> Vec<&'static str> {
                vec![#(#field_name_strs),*]
            }
            
            fn column_name_at(index: usize) -> Option<&'static str> {
                let names = [#(#field_name_strs),*];
                names.get(index).copied()
            }
            
            fn col_expr(field_name: &str) -> Option<polars::prelude::Expr> {
                match field_name {
                    #(#field_name_strs => Some(polars::prelude::col(#field_name_strs)),)*
                    _ => None,
                }
            }
        }
    };

    TokenStream::from(expanded)
}