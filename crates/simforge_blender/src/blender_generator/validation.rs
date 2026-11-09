//! Recipe checks that apply before Blender is touched.

use simforge_core::{AssetRecipe, Error, GeometrySource, Result};
use simforge_graph::Operation;

/// Blender keeps at most this many bytes of an ID name and cuts longer names, so a recipe object
/// name beyond it would no longer find its object by name (observed with Blender 5.2.2).
const MAX_ID_NAME_BYTES: usize = 255;

fn check_object_name(name: &str) -> Result<()> {
    if name.len() > MAX_ID_NAME_BYTES {
        return Err(Error::InvalidRecipe(format!(
            "Blender object names hold at most {MAX_ID_NAME_BYTES} bytes; got {} bytes",
            name.len()
        )));
    }
    Ok(())
}

pub(super) fn validate_blender_recipe(recipe: &AssetRecipe) -> Result<()> {
    for object in &recipe.objects {
        check_object_name(&object.name)?;
        match &object.geometry {
            GeometrySource::Graph { graph } => {
                for operation in graph.nodes.values() {
                    match operation {
                        Operation::Cube { .. }
                        | Operation::Grid { .. }
                        | Operation::UvSphere { .. }
                        | Operation::Cylinder { .. }
                        | Operation::Cone { .. }
                        | Operation::Transform { .. }
                        | Operation::Join { .. }
                        | Operation::NoiseDisplace { .. } => {}
                        _ => {
                            return Err(Error::Unsupported(format!(
                                "BlenderGenerator does not support graph operation {operation:?}"
                            )));
                        }
                    }
                }
            }
            GeometrySource::Mesh { .. } | GeometrySource::Import { .. } => {}
            _ => {
                return Err(Error::Unsupported(format!(
                    "BlenderGenerator does not support geometry source {:?}",
                    object.geometry
                )));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use simforge_core::{AssetKind, ObjectSpec};
    use simforge_graph::Graph;

    #[test]
    fn object_names_must_fit_blender_id_names() {
        let recipe = |name: &str| {
            AssetRecipe::new(
                "names",
                AssetKind::Model,
                "blender",
                vec![ObjectSpec::new(
                    name,
                    GeometrySource::Graph {
                        graph: Graph::cube([1.0; 3]),
                    },
                )],
            )
        };
        // Two-byte characters: Blender would cut a longer name inside one.
        let longest = format!("{}a", "\u{e9}".repeat(127));
        assert_eq!(longest.len(), 255);
        validate_blender_recipe(&recipe(&longest)).expect("a 255-byte name fits");

        let error = validate_blender_recipe(&recipe(&format!("{longest}a")))
            .expect_err("a 256-byte name does not fit");
        assert!(
            matches!(&error, Error::InvalidRecipe(message) if message.contains("256 bytes")),
            "{error}"
        );
    }
}
