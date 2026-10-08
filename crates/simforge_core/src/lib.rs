//! Portable contracts shared by `SimForge` generators and orchestration crates.
//!
//! Recipes and generated data are validated against [`GenerationLimits`]. A
//! [`Generator`] declares its formats and version through [`GeneratorDescriptor`]
//! and receives a [`GenerationRequest`] for each variant. The engine uses the
//! descriptor and declared input files when identifying cached output.

mod cancellation;
mod catalog;
mod error;
mod generation;
mod recipe;
mod scene;
mod seed;

pub use cancellation::CancellationToken;
pub use catalog::{AssetCatalog, CatalogAsset, CatalogParameter, ParameterType};
pub use error::{Error, Result};
pub use generation::{
    Artifact, AssetManifest, ExecutionModel, GenerationOutput, GenerationRequest, Generator,
    GeneratorDescriptor, ProducedArtifact, canonical_hash,
};
pub use recipe::{
    AssetKind, AssetRecipe, GeometrySource, Material, Mesh, ObjectSpec, OutputFormat,
    ParseOutputFormatError, Transform,
};
pub use scene::{Bounds, GenerationLimits, GeometryStats, MeshObject, Scene};
pub use seed::Seed;

/// Maximum JSON bytes accepted for recipes and raw mesh input.
pub const MAX_RECIPE_JSON_BYTES: usize = 1_048_576;
/// Maximum JSON bytes accepted for generation batches.
pub const MAX_BATCH_JSON_BYTES: usize = 8_388_608;
/// Maximum JSON bytes accepted for asset catalogs.
pub const MAX_CATALOG_JSON_BYTES: usize = 8_388_608;

/// Re-export of the portable graph contract types and validation API.
pub use simforge_graph;

#[cfg(test)]
mod extension_key_tests {
    use super::{AssetRecipe, GenerationLimits};

    #[test]
    fn extension_keys_follow_namespace_grammar() {
        for key in ["a:b", "vendor_1:feature-x.v2", "blender:operations"] {
            let mut recipe = AssetRecipe::cube("cube", [1.0; 3]);
            recipe
                .extensions
                .insert(key.into(), serde_json::Value::Null);
            assert!(
                recipe.validate(&GenerationLimits::default()).is_ok(),
                "valid extension key {key:?} was rejected"
            );
        }

        for key in [
            "a:b:c", "a b:c", "a:b c", "a:\tb", ":b", "a:", ":", "A:b", "a:B", "a:b/c", "a:b@c",
        ] {
            let mut recipe = AssetRecipe::cube("cube", [1.0; 3]);
            recipe
                .extensions
                .insert(key.into(), serde_json::Value::Null);
            assert!(
                recipe.validate(&GenerationLimits::default()).is_err(),
                "invalid extension key {key:?} was accepted"
            );
        }
    }
}
