// Generated from the Rust report types by crates/simforge_web/src/lib.rs; do not edit.
// Regenerate: SIMFORGE_WEB_UPDATE_TS=1 cargo test --manifest-path crates/simforge_web/Cargo.toml --locked

export type Bounds = { 
/**
 * Minimum coordinate on each axis.
 */
min: [number, number, number], 
/**
 * Maximum coordinate on each axis.
 */
max: [number, number, number], };

export type GeometryStats = { 
/**
 * Number of mesh objects.
 */
objects: number, 
/**
 * Total number of mesh positions, including unused positions.
 */
vertices: number, 
/**
 * Total number of triangle entries.
 */
triangles: number, 
/**
 * Bounds over all mesh positions, absent when there are no positions.
 */
bounds: Bounds | null, };

export type Mesh = { 
/**
 * Vertex positions in meters and right-handed Z-up coordinates.
 */
positions: Array<[number, number, number]>, 
/**
 * Triangle vertex indices into [`Mesh::positions`].
 */
triangles: Array<[number, number, number]>, 
/**
 * Optional normals, either empty or one per position.
 */
normals: Array<[number, number, number]>, 
/**
 * Optional UV coordinates, either empty or one per position.
 */
uvs: Array<[number, number]>, };

export type Material = { 
/**
 * RGBA base color; every component is in `[0, 1]`.
 */
base_color: [number, number, number, number], 
/**
 * Metallic factor in `[0, 1]`.
 */
metallic: number, 
/**
 * Roughness factor in `[0, 1]`.
 */
roughness: number, };

export type MeshObject = { 
/**
 * Nonempty object name, unique within its scene.
 */
name: string, 
/**
 * Geometry for this object.
 */
mesh: Mesh, 
/**
 * Material values attached to this object, if present.
 */
material: Material | null, };

export type Scene = { 
/**
 * Scene objects in output order.
 */
objects: Array<MeshObject>, };

export type MeshQuality = { 
/**
 * Version of this report's serialized schema.
 */
schema_version: number, 
/**
 * Number of vertex positions in the mesh, including unused positions.
 */
vertices: number, 
/**
 * Number of triangles in the mesh, including degenerate triangles.
 */
triangles: number, 
/**
 * Number of distinct undirected index pairs used as edges by nondegenerate triangles.
 */
unique_edges: number, 
/**
 * Number of topology edges incident to exactly one nondegenerate triangle.
 */
boundary_edges: number, 
/**
 * Number of topology edges incident to more than two nondegenerate triangles.
 */
nonmanifold_edges: number, 
/**
 * Number of edges with exactly two incident triangles that traverse the edge in the same direction.
 */
inconsistent_winding_edges: number, 
/**
 * Number of edge-connected components among nondegenerate triangles.
 */
connected_components: number, 
/**
 * Number of vertex indices unused by every triangle, including degenerate triangles.
 */
isolated_vertices: number, 
/**
 * Number of repeated-index or geometrically zero-area triangles.
 */
degenerate_triangles: number, 
/**
 * Sum of nondegenerate triangle areas, or `None` if the finite result is not representable as `f64`.
 */
surface_area: number | null, 
/**
 * Algebraic signed volume, present only for a nonempty closed, consistently wound edge-manifold mesh
 * without degenerate triangles and when the finite result is representable as `f64`.
 */
signed_volume: number | null, };

export type ObjectQualityReport = { object_name: string, metrics: MeshQuality, };

export type AssetReport = { schema_version: 1, recipe_hash: string, seed: string, scene: Scene, stats: GeometryStats, quality: Array<ObjectQualityReport>, };
