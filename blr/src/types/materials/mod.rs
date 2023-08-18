pub mod material;

pub use material::Material;

pub type Texture<'py> = &'py pyo3::PyAny;
