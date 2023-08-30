//! Low-level "unsafe" bindings for the Python module of Blender ([`bpy`](https://docs.blender.org/api/latest/)).
#![allow(non_snake_case, clippy::too_many_arguments)]

use crate::{enums::*, SimulationApp, SimulationConfig};
use pyo3::{types::PyDict, Py, PyAny, PyObject};
use pyo3_macros_more::bind_python;
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

pub mod isaac;
