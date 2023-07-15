//! Derive macros of SimForge.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DataStruct, DeriveInput, Fields};

/// Derive macro for `From<Struct> for Py<PyDict>`.
#[proc_macro_derive(StructIntoPyDict)]
pub fn derive_struct_into_pydict(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_type = input.ident;

    let fields = match &input.data {
        Data::Struct(DataStruct {
            fields: Fields::Named(fields),
            ..
        }) => &fields.named,
        _ => panic!("StructIntoPyDict can only be derived for structs with named fields"),
    };
    let field_names = fields.iter().map(|field| &field.ident);

    let expanded = quote! {
        #[automatically_derived]
        impl From<#struct_type> for Py<PyDict> {
            fn from(obj: #struct_type) -> Self {
                Python::with_gil(|py| {
                    let kwargs = PyDict::new(py);
                    #(
                        kwargs.set_item(intern!(py, stringify!(#field_names)), obj.#field_names).unwrap();
                    )*
                    kwargs.into()
                })
            }
        }
    };

    TokenStream::from(expanded)
}
