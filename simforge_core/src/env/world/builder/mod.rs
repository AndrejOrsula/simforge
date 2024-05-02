pub mod declarative;
pub mod procedural;

pub use declarative::DeclarativeWorldBuilder;
pub use procedural::ProceduralWorldBuilder;

pub trait WorldBuilder {}
