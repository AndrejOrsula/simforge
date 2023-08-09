//! Wrapper for Blender's bpy module.

use super::{
    enums::{Alignment, ContextMode, ObjectMode, SnapElement},
    types::{Collection, Object, ObjectCollection},
};
use crate::{error::Result, macros::*};
use derive_more::Deref;
use pyo3::{
    intern,
    types::{PyAny, PyDict},
    Py, PyObject, Python,
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

pub mod app;
pub mod context;
pub mod data;
pub mod ops;
pub mod types;
pub mod utils;
