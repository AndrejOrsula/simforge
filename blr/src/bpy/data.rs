//! Bindings for [`bpy.data`](https://docs.blender.org/api/latest/bpy.data.html).
use super::*;

bind_python! {
    { with_gil::actions as pub actions() -> Result<Collection> }
    { with_gil::armatures as pub armatures() -> Result<Collection> }
    { with_gil::brushes as pub brushes() -> Result<Collection> }
    { with_gil::cache_files as pub cache_files() -> Result<Collection> }
    { with_gil::cameras as pub cameras() -> Result<Collection> }
    { with_gil::collections as pub collections() -> Result<Collection> }
    { with_gil::curves as pub curves() -> Result<Collection> }
    { with_gil::filepath as pub filepath() -> Result<PathBuf> }
    { with_gil::fonts as pub fonts() -> Result<Collection> }
    { with_gil::grease_pencils as pub grease_pencils() -> Result<Collection> }
    { with_gil::hair_curves as pub hair_curves() -> Result<Collection> }
    { with_gil::images as pub images() -> Result<Collection> }
    { with_gil::is_dirty as pub is_dirty() -> Result<bool> }
    { with_gil::is_saved as pub is_saved() -> Result<bool> }
    { with_gil::lattices as pub lattices() -> Result<Collection> }
    { with_gil::libraries as pub libraries() -> Result<Collection> }
    { with_gil::lightprobes as pub lightprobes() -> Result<Collection> }
    { with_gil::lights as pub lights() -> Result<Collection> }
    { with_gil::linestyles as pub linestyles() -> Result<Collection> }
    { with_gil::masks as pub masks() -> Result<Collection> }
    { with_gil::materials as pub materials() -> Result<Collection> }
    { with_gil::meshes as pub meshes() -> Result<Collection> }
    { with_gil::metaballs as pub metaballs() -> Result<Collection> }
    { with_gil::movieclips as pub movieclips() -> Result<Collection> }
    { with_gil::node_groups as pub node_groups() -> Result<NodeTrees> }
    { with_gil::objects as pub objects() -> Result<ObjectCollection> }
    { with_gil::orphans_purge as pub orphans_purge(do_local_ids: bool, do_linked_ids: bool, do_recursive: bool) -> Result<isize> }
    { with_gil::paint_curves as pub paint_curves() -> Result<Collection> }
    { with_gil::palettes as pub palettes() -> Result<Collection> }
    { with_gil::particles as pub particles() -> Result<Collection> }
    { with_gil::pointclouds as pub pointclouds() -> Result<Collection> }
    { with_gil::scenes as pub scenes() -> Result<Collection> }
    { with_gil::screens as pub screens() -> Result<Collection> }
    { with_gil::shape_keys as pub shape_keys() -> Result<Collection> }
    { with_gil::sounds as pub sounds() -> Result<Collection> }
    { with_gil::speakers as pub speakers() -> Result<Collection> }
    { with_gil::temp_data as pub temp_data() -> Result<PyObject> }
    { with_gil::texts as pub texts() -> Result<Collection> }
    { with_gil::textures as pub textures() -> Result<Collection> }
    { with_gil::use_autopack as pub use_autopack() -> Result<bool> }
    { with_gil::user_map as pub user_map() -> Result<Py<PyDict>> }
    { with_gil::version as pub version() -> Result<[u8; 3]> }
    { with_gil::volumes as pub volumes() -> Result<Collection> }
    { with_gil::window_managers as pub window_managers() -> Result<Collection> }
    { with_gil::workspaces as pub workspaces() -> Result<Collection> }
    { with_gil::worlds as pub worlds() -> Result<Collection> }
}

pub mod with_gil {
    use super::*;

    bind_python! { bpy.data.actions => pub fn actions(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.armatures => pub fn armatures(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.brushes => pub fn brushes(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.cache_files => pub fn cache_files(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.cameras => pub fn cameras(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.collections => pub fn collections(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.curves => pub fn curves(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.filepath => pub fn filepath(py: Python) -> Result<PathBuf> }
    bind_python! { bpy.data.fonts => pub fn fonts(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.grease_pencils => pub fn grease_pencils(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.hair_curves => pub fn hair_curves(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.images => pub fn images(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.is_dirty => pub fn is_dirty(py: Python) -> Result<bool> }
    bind_python! { bpy.data.is_saved => pub fn is_saved(py: Python) -> Result<bool> }
    bind_python! { bpy.data.lattices => pub fn lattices(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.libraries => pub fn libraries(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.lightprobes => pub fn lightprobes(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.lights => pub fn lights(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.linestyles => pub fn linestyles(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.masks => pub fn masks(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.materials => pub fn materials(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.meshes => pub fn meshes(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.metaballs => pub fn metaballs(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.movieclips => pub fn movieclips(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.node_groups => pub fn node_groups(py: Python) -> Result<NodeTrees> }
    bind_python! { bpy.data.objects => pub fn objects(py: Python) -> Result<ObjectCollection> }
    bind_python! { bpy.data.orphans_purge() => pub fn orphans_purge(py: Python, do_local_ids: bool, do_linked_ids: bool, do_recursive: bool) -> Result<isize> }
    bind_python! { bpy.data.paint_curves => pub fn paint_curves(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.palettes => pub fn palettes(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.particles => pub fn particles(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.pointclouds => pub fn pointclouds(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.scenes => pub fn scenes(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.screens => pub fn screens(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.shape_keys => pub fn shape_keys(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.sounds => pub fn sounds(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.speakers => pub fn speakers(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.temp_data() => pub fn temp_data(py: Python) -> Result<&PyAny> }
    bind_python! { bpy.data.texts => pub fn texts(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.textures => pub fn textures(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.use_autopack => pub fn use_autopack(py: Python) -> Result<bool> }
    bind_python! { bpy.data.user_map() => pub fn user_map(py: Python) -> Result<&PyDict> }
    bind_python! { bpy.data.version => pub fn version(py: Python) -> Result<[u8; 3]> }
    bind_python! { bpy.data.volumes => pub fn volumes(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.window_managers => pub fn window_managers(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.workspaces => pub fn workspaces(py: Python) -> Result<Collection> }
    bind_python! { bpy.data.worlds => pub fn worlds(py: Python) -> Result<Collection> }
}
