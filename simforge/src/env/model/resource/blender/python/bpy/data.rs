//! <https://docs.blender.org/api/latest/bpy.data.html>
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
    { with_gil::node_groups as pub node_groups() -> Result<Collection> }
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

    bind_python! {
        { bpy.data.actions => pub actions(py: Python) -> Result<Collection> }
        { bpy.data.armatures => pub armatures(py: Python) -> Result<Collection> }
        { bpy.data.brushes => pub brushes(py: Python) -> Result<Collection> }
        { bpy.data.cache_files => pub cache_files(py: Python) -> Result<Collection> }
        { bpy.data.cameras => pub cameras(py: Python) -> Result<Collection> }
        { bpy.data.collections => pub collections(py: Python) -> Result<Collection> }
        { bpy.data.curves => pub curves(py: Python) -> Result<Collection> }
        { bpy.data.filepath => pub filepath(py: Python) -> Result<PathBuf> }
        { bpy.data.fonts => pub fonts(py: Python) -> Result<Collection> }
        { bpy.data.grease_pencils => pub grease_pencils(py: Python) -> Result<Collection> }
        { bpy.data.hair_curves => pub hair_curves(py: Python) -> Result<Collection> }
        { bpy.data.images => pub images(py: Python) -> Result<Collection> }
        { bpy.data.is_dirty => pub is_dirty(py: Python) -> Result<bool> }
        { bpy.data.is_saved => pub is_saved(py: Python) -> Result<bool> }
        { bpy.data.lattices => pub lattices(py: Python) -> Result<Collection> }
        { bpy.data.libraries => pub libraries(py: Python) -> Result<Collection> }
        { bpy.data.lightprobes => pub lightprobes(py: Python) -> Result<Collection> }
        { bpy.data.lights => pub lights(py: Python) -> Result<Collection> }
        { bpy.data.linestyles => pub linestyles(py: Python) -> Result<Collection> }
        { bpy.data.masks => pub masks(py: Python) -> Result<Collection> }
        { bpy.data.materials => pub materials(py: Python) -> Result<Collection> }
        { bpy.data.meshes => pub meshes(py: Python) -> Result<Collection> }
        { bpy.data.metaballs => pub metaballs(py: Python) -> Result<Collection> }
        { bpy.data.movieclips => pub movieclips(py: Python) -> Result<Collection> }
        { bpy.data.node_groups => pub node_groups(py: Python) -> Result<Collection> }
        { bpy.data.objects => pub objects(py: Python) -> Result<Collection> }
        { bpy.data.orphans_purge() => pub orphans_purge(py: Python, do_local_ids: bool, do_linked_ids: bool, do_recursive: bool) -> Result<isize> }
        { bpy.data.paint_curves => pub paint_curves(py: Python) -> Result<Collection> }
        { bpy.data.palettes => pub palettes(py: Python) -> Result<Collection> }
        { bpy.data.particles => pub particles(py: Python) -> Result<Collection> }
        { bpy.data.pointclouds => pub pointclouds(py: Python) -> Result<Collection> }
        { bpy.data.scenes => pub scenes(py: Python) -> Result<Collection> }
        { bpy.data.screens => pub screens(py: Python) -> Result<Collection> }
        { bpy.data.shape_keys => pub shape_keys(py: Python) -> Result<Collection> }
        { bpy.data.sounds => pub sounds(py: Python) -> Result<Collection> }
        { bpy.data.speakers => pub speakers(py: Python) -> Result<Collection> }
        { bpy.data.temp_data() => pub temp_data(py: Python) -> Result<&PyAny> }
        { bpy.data.texts => pub texts(py: Python) -> Result<Collection> }
        { bpy.data.textures => pub textures(py: Python) -> Result<Collection> }
        { bpy.data.use_autopack => pub use_autopack(py: Python) -> Result<bool> }
        { bpy.data.user_map() => pub user_map(py: Python) -> Result<&PyDict> }
        { bpy.data.version => pub version(py: Python) -> Result<[u8; 3]> }
        { bpy.data.volumes => pub volumes(py: Python) -> Result<Collection> }
        { bpy.data.window_managers => pub window_managers(py: Python) -> Result<Collection> }
        { bpy.data.workspaces => pub workspaces(py: Python) -> Result<Collection> }
        { bpy.data.worlds => pub worlds(py: Python) -> Result<Collection> }
    }
}
