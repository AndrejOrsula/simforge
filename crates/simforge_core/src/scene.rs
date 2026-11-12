//! Scene, geometry metrics, and generation limits.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use simforge_graph::GraphLimits;

use crate::{Error, Material, Mesh, Result, recipe};

/// Axis-aligned bounds in right-handed Z-up coordinates, in meters.
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bounds {
    /// Minimum coordinate on each axis.
    pub min: [f64; 3],
    /// Maximum coordinate on each axis.
    pub max: [f64; 3],
}

#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Aggregate object and geometry counts with optional scene bounds.
///
/// This report record intentionally supports struct update syntax with
/// [`Default`].
pub struct GeometryStats {
    /// Number of mesh objects.
    pub objects: usize,
    /// Total number of mesh positions, including unused positions.
    pub vertices: usize,
    /// Total number of triangle entries.
    pub triangles: usize,
    /// Bounds over all mesh positions, absent when there are no positions.
    pub bounds: Option<Bounds>,
}

#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Mesh, name, and optional inline material for a scene object.
#[non_exhaustive]
pub struct MeshObject {
    /// Nonempty object name, unique within its scene.
    pub name: String,
    /// Geometry for this object.
    pub mesh: Mesh,
    /// Material values attached to this object, if present.
    pub material: Option<Material>,
}

impl MeshObject {
    /// Create a named mesh object without an inline material.
    ///
    /// Assign [`MeshObject::material`] afterward when needed. This constructor
    /// does not validate the data; call [`Scene::validate`].
    #[must_use]
    pub fn new(name: impl Into<String>, mesh: Mesh) -> Self {
        Self {
            name: name.into(),
            mesh,
            material: None,
        }
    }
}

#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
/// Collection of mesh objects used by generators and exporters.
///
/// This collection intentionally supports struct update syntax with
/// [`Default`]. Call [`Scene::validate`] before exporting caller-supplied data.
pub struct Scene {
    /// Scene objects in output order.
    pub objects: Vec<MeshObject>,
}

impl Scene {
    /// # Errors
    ///
    /// Returns [`Error::InvalidRecipe`] when an object, mesh, or material is
    /// invalid, or when geometry counts overflow.
    pub fn validate(&self) -> Result<GeometryStats> {
        let mut stats = GeometryStats::default();
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        let mut has_points = false;
        let mut names = BTreeSet::new();
        for object in &self.objects {
            validate_scene_object(
                object,
                &mut names,
                &mut stats,
                &mut min,
                &mut max,
                &mut has_points,
            )?;
        }
        stats.bounds = has_points.then_some(Bounds { min, max });
        Ok(stats)
    }

    /// # Errors
    ///
    /// Returns the same validation errors as [`Scene::validate`].
    pub fn metrics(&self) -> Result<GeometryStats> {
        self.validate()
    }
}

fn validate_scene_object<'a>(
    object: &'a MeshObject,
    names: &mut BTreeSet<&'a str>,
    stats: &mut GeometryStats,
    min: &mut [f64; 3],
    max: &mut [f64; 3],
    has_points: &mut bool,
) -> Result<()> {
    recipe::validate_name("object", &object.name)?;
    if !names.insert(&object.name) {
        return Err(Error::InvalidRecipe(format!(
            "duplicate scene object name {:?}",
            object.name
        )));
    }
    object.mesh.validate()?;
    if let Some(material) = &object.material {
        material.validate()?;
    }
    accumulate_scene_counts(object, stats)?;
    include_scene_positions(object, min, max, has_points);
    Ok(())
}

fn accumulate_scene_counts(object: &MeshObject, stats: &mut GeometryStats) -> Result<()> {
    stats.objects = stats
        .objects
        .checked_add(1)
        .ok_or_else(|| Error::InvalidRecipe("scene object count overflow".into()))?;
    stats.vertices = stats
        .vertices
        .checked_add(object.mesh.positions.len())
        .ok_or_else(|| Error::InvalidRecipe("scene vertex count overflow".into()))?;
    stats.triangles = stats
        .triangles
        .checked_add(object.mesh.triangles.len())
        .ok_or_else(|| Error::InvalidRecipe("scene triangle count overflow".into()))?;
    Ok(())
}

fn include_scene_positions(
    object: &MeshObject,
    min: &mut [f64; 3],
    max: &mut [f64; 3],
    has_points: &mut bool,
) {
    for point in &object.mesh.positions {
        *has_points = true;
        for axis in 0..3 {
            min[axis] = min[axis].min(point[axis]);
            max[axis] = max[axis].max(point[axis]);
        }
    }
}

/// Per-generation bounds applied by recipe validation and the engine.
///
/// The defaults cap graph size, geometry counts, artifacts, declared input bytes,
/// and batch variants. These checks bound accepted inputs and outputs; they are
/// not operating-system memory or disk quotas for backend work.
///
/// This options record intentionally supports struct update syntax with
/// [`Default`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GenerationLimits {
    /// Limits for each graph embedded in the recipe.
    pub graph: GraphLimits,
    /// Maximum recipe or scene object count.
    pub max_objects: usize,
    /// Maximum total vertices across recipe objects.
    pub max_vertices: usize,
    /// Maximum total triangles across recipe objects.
    pub max_triangles: usize,
    /// Maximum aggregate bytes of produced artifacts.
    pub max_artifact_bytes: u64,
    /// Maximum aggregate bytes of declared input files.
    pub max_input_bytes: u64,
    /// Maximum number of generated variants or batch jobs.
    pub max_variants: u32,
}

impl Default for GenerationLimits {
    fn default() -> Self {
        Self {
            graph: GraphLimits {
                max_nodes: 10_000,
                max_edges: 100_000,
                max_depth: 512,
                max_vertices: 10_000_000,
                max_triangles: 20_000_000,
            },
            max_objects: 10_000,
            max_vertices: 10_000_000,
            max_triangles: 20_000_000,
            max_artifact_bytes: 4 * 1024 * 1024 * 1024,
            max_input_bytes: 1024 * 1024 * 1024,
            max_variants: 10_000,
        }
    }
}
