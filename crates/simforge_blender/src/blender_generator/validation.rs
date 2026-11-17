//! Recipe checks that apply before Blender is touched.

use simforge_core::{AssetRecipe, Error, GeometrySource, Result};
use simforge_graph::{Graph, Operation};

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
            GeometrySource::Graph { graph } => check_graph_operations(graph)?,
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

/// Rejects graph operations the Geometry Nodes translation does not know.
fn check_graph_operations(graph: &Graph) -> Result<()> {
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
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use simforge_core::{AssetKind, Mesh, ObjectSpec};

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

    #[test]
    fn every_graph_operation_and_geometry_source_is_accepted() {
        use std::collections::BTreeMap;

        let operations = BTreeMap::from([
            ("cube".to_owned(), Operation::Cube { size: [1.0; 3] }),
            (
                "grid".to_owned(),
                Operation::Grid {
                    size: [1.0; 2],
                    subdivisions: [1; 2],
                },
            ),
            (
                "sphere".to_owned(),
                Operation::UvSphere {
                    radius: 1.0,
                    segments: 4,
                    rings: 3,
                },
            ),
            (
                "cylinder".to_owned(),
                Operation::Cylinder {
                    radius: 1.0,
                    depth: 1.0,
                    segments: 3,
                },
            ),
            (
                "cone".to_owned(),
                Operation::Cone {
                    radius: 1.0,
                    depth: 1.0,
                    segments: 3,
                },
            ),
            (
                "moved".to_owned(),
                Operation::Transform {
                    input: "cube".into(),
                    translation: [0.0; 3],
                    rotation_xyz: [0.0; 3],
                    scale: [1.0; 3],
                },
            ),
            (
                "noisy".to_owned(),
                Operation::NoiseDisplace {
                    input: "sphere".into(),
                    amplitude: 0.1,
                    frequency: 1.0,
                    seed: 0,
                },
            ),
            (
                "all".to_owned(),
                Operation::Join {
                    inputs: ["grid", "cylinder", "cone", "moved", "noisy"]
                        .map(String::from)
                        .to_vec(),
                },
            ),
        ]);
        let recipe = AssetRecipe::new(
            "sources",
            AssetKind::Scene,
            "blender",
            vec![
                ObjectSpec::new(
                    "graph",
                    GeometrySource::Graph {
                        graph: Graph::new(operations, "all"),
                    },
                ),
                ObjectSpec::new(
                    "mesh",
                    GeometrySource::Mesh {
                        mesh: Mesh::new(Vec::new(), Vec::new()),
                    },
                ),
                ObjectSpec::new(
                    "import",
                    GeometrySource::Import {
                        path: "model.glb".into(),
                    },
                ),
            ],
        );
        validate_blender_recipe(&recipe).expect("every portable operation and source is supported");
    }
}
