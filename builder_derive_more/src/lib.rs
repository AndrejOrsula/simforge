//! Derive macros of SimForge.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DataStruct, DeriveInput, Fields, Ident};

/// Derive macro `ToPyDict` and `From<T> for Py<PyDict>`.
#[allow(non_snake_case)]
#[proc_macro_derive(ToPyDict)]
pub fn derive_ToPyDict(input: TokenStream) -> TokenStream {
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
        impl ToPyDict for #struct_ident {
            fn to_pydict<'py>(& self, py: Python<'py>) -> Result<&'py PyDict> {
                let kwargs = PyDict::new(py);
                #(
                    kwargs.set_item(intern!(py, stringify!(#field_names)), &self.#field_names)?;
                )*
                Ok(kwargs)
            }
        }

        #[automatically_derived]
        impl From<#struct_ident> for Py<PyDict>
        where
            #struct_ident: ToPyDict,
        {
            fn from(value: #struct_ident) -> Self {
                Python::with_gil(|py| {
                    value.to_pydict(py).unwrap().into()
                })
            }
        }
    };

    TokenStream::from(expanded)
}

/// Derive macro `From<T> for TBuilder`.
#[allow(non_snake_case)]
#[proc_macro_derive(IntoBuilder)]
pub fn derive_IntoBuilder(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_ident = input.ident;
    let struct_builder_ident = Ident::new(&format!("{}Builder", struct_ident), struct_ident.span());

    let fields = match &input.data {
        Data::Struct(DataStruct {
            fields: Fields::Named(fields),
            ..
        }) => &fields.named,
        _ => panic!("Trait Into<{struct_ident}Builder> cannot be derived for {struct_ident} because it is not a struct with named fields"),
    };
    let field_names = fields.iter().map(|field| &field.ident);

    let expanded = quote! {
        #[automatically_derived]
        impl From<#struct_ident> for #struct_builder_ident {
            fn from(value: #struct_ident) -> Self {
                Self {
                    #(
                        #field_names: Some(value.#field_names),
                    )*
                }
            }
        }
    };

    TokenStream::from(expanded)
}
