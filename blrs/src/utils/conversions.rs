use crate::error::Result;
use pyo3::{types::PyDict, Python};

pub trait ToPyDict {
    fn to_pydict<'py>(&self, py: Python<'py>) -> Result<&'py PyDict>;
}
