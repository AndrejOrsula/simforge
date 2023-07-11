//! Derive macros of SimForge.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput};

/// TODO: Replace bevy reflect with manually getting all the fields of a struct and knowing their types and then using downcast_ref_unsafe on them
#[proc_macro_derive(TryIntoPyDict)]
pub fn derive_try_into_pydict(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    // Get the name of the structure the derive is on. For example if we have:
    // ```rust
    // #[derive(TryIntoPyDict)]
    // struct MyStruct;
    // ```
    // `name` will be "MyStruct"
    let name = input.ident;

    // Finally produce a `impl` block for our trait. Using `#` to interpolate are above token iterators
    let expanded = quote! {
        #[automatically_derived]
        impl TryFrom<#name> for Py<PyDict> {
            type Error = SimforgeError;
            fn try_from(obj: #name) -> Result<Self> {
                Python::with_gil(|py| {
                    let kwargs = PyDict::new(py);

                    for (index, value) in obj.iter_fields().enumerate() {
                        let key = obj.name_at(index).unwrap();

                        if let Some(value) = value.downcast_ref::<usize>() {
                            kwargs.set_item(key, value)?;
                        } else if let Some(value) = value.downcast_ref::<isize>() {
                            kwargs.set_item(key, value)?;
                        } else if let Some(value) = value.downcast_ref::<bool>() {
                            kwargs.set_item(key, value)?;
                        } else if let Some(value) = value.downcast_ref::<f64>() {
                            kwargs.set_item(key, value)?;
                        } else if let Some(value) = value.downcast_ref::<String>() {
                            kwargs.set_item(key, value)?;
                        } else {
                            return Err(SimforgeError::ConversionError(format!(
                                "The data type '{}' of key '{}' is not supported during creation of \
                                 a new PyDict from {:?}",
                                value.type_name(),
                                key,
                                obj
                            )));
                        }
                    }

                    let kwargs = kwargs.into();

                    Ok(kwargs)
                })
            }
        }
    };

    TokenStream::from(expanded)
}
