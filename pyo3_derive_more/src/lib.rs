//! More procedural macros for PyO3.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DataStruct, DeriveInput, Fields};

/// Derive macro `IntoPyDict` and `From<T> for Py<PyDict>` for struct with named fields.
#[allow(non_snake_case)]
#[proc_macro_derive(StructIntoPyDict)]
pub fn derive_IntoPyDict(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_ident = input.ident;

    let fields = match &input.data {
        Data::Struct(DataStruct {
            fields: Fields::Named(fields),
            ..
        }) => &fields.named,
        _ => panic!("Trait Into<Py<PyDict>> cannot be derived for {struct_ident} because it is not a struct with named fields"),
    };
    let field_names = fields.iter().map(|field| &field.ident);

    let expanded = quote! {
        #[automatically_derived]
        impl pyo3::types::IntoPyDict for #struct_ident {
            fn into_py_dict(self, py: pyo3::Python) -> &pyo3::types::PyDict {
                let kwargs = pyo3::types::PyDict::new(py);
                #(
                    kwargs.set_item(pyo3::intern!(py, stringify!(#field_names)), self.#field_names).expect(format!("Failed to convert field '{}' of struct '{}' into PyDict item", stringify!(#field_names), stringify!(#struct_ident)).as_str());
                )*
                kwargs
            }
        }

        #[automatically_derived]
        impl From<#struct_ident> for pyo3::Py<pyo3::types::PyDict>
        where
            #struct_ident: pyo3::types::IntoPyDict,
        {
            fn from(value: #struct_ident) -> Self {
                pyo3::Python::with_gil(|py| {
                    pyo3::types::IntoPyDict::into_py_dict(value, py).into()
                })
            }
        }
    };

    TokenStream::from(expanded)
}
