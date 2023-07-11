// use crate::utils::{Result, SimforgeError};
// use bevy_reflect::prelude::*;
// use bevy_reflect::Reflect;
// use figment::{
//     providers::{Env, Format},
//     Figment,
// };
// use pyo3::prelude::*;
// use pyo3::types::{IntoPyDict, PyDict};
// use serde::Deserialize;
// use std::convert::{From, TryFrom, TryInto};
// use std::fmt::Debug;

// impl<T: Reflect + Struct + Debug> TryFrom<T> for Py<PyDict> {
//     type Error = SimforgeError;
//     fn try_from(obj: T) -> Result<Self> {
//         Python::with_gil(|py| {
//             let kwargs = PyDict::new(py);

//             for (index, value) in obj.iter_fields().enumerate() {
//                 let key = obj.name_at(index).unwrap();

//                 if let Some(value) = value.downcast_ref::<usize>() {
//                     kwargs.set_item(key, value)?;
//                 } else if let Some(value) = value.downcast_ref::<isize>() {
//                     kwargs.set_item(key, value)?;
//                 } else if let Some(value) = value.downcast_ref::<bool>() {
//                     kwargs.set_item(key, value)?;
//                 } else if let Some(value) = value.downcast_ref::<f64>() {
//                     kwargs.set_item(key, value)?;
//                 } else if let Some(value) = value.downcast_ref::<String>() {
//                     kwargs.set_item(key, value)?;
//                 } else {
//                     return Err(SimforgeError::ConversionError(format!(
//                         "The data type '{}' of key '{}' is not supported during creation of \
//                              a new PyDict from {:?}",
//                         value.type_name(),
//                         key,
//                         obj
//                     )));
//                 }
//             }

//             Ok(kwargs.into())
//         })
//     }
// }
