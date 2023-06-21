use super::{DescriptionFormatExport, DescriptionFormatImport};

pub mod blend;
pub mod gltf;
pub mod mjcf;
pub mod sdf;
pub mod urdf;
pub mod usd;

pub use self::blend::Blend;
pub use gltf::Gltf;
pub use mjcf::Mjcf;
pub use sdf::Sdf;
pub use urdf::Urdf;
pub use usd::Usd;

pub trait DescriptionFormat {}

pub enum SupportedFormat {
    Blend(Blend),
    Gltf(Gltf),
    Mjcf(Mjcf),
    Sdf(Sdf),
    Urdf(Urdf),
    Usd(Usd),
}
