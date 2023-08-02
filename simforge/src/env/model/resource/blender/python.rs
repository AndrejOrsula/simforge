use crate::macros::*;
use std::collections::HashSet;

// Public
bind_python! {
    {
        /// Call <https://docs.blender.org/api/latest/bpy.ops.wm.html#bpy.ops.wm.read_factory_settings>
        bpy.ops.wm.read_factory_settings() => pub read_factory_settings(use_empty: bool) -> Result<HashSet<String>>
    }
    {
        /// Call <https://docs.blender.org/api/latest/bpy.ops.wm.html#bpy.ops.wm.quit_blender>
        bpy.ops.wm.quit_blender() => pub quit_blender()
    }
    {
        /// Call <https://docs.blender.org/api/latest/bpy.ops.screen.html#bpy.ops.screen.spacedata_cleanup>
        bpy.ops.screen.spacedata_cleanup() => pub spacedata_cleanup()
    }
    {
        /// Call <https://docs.blender.org/api/latest/bpy.ops.script.html#bpy.ops.script.reload>
        bpy.ops.script.reload() => pub script_reload()
    }
    {
        /// Call <https://docs.blender.org/api/latest/bpy.ops.script.html#bpy.ops.script.reload>
        bpy.ops.outliner.orphans_purge() => pub orphans_purge(do_local_ids: bool, do_linked_ids: bool, do_recursive: bool)
    }
    {
        /// Get <https://docs.blender.org/api/latest/bpy.app.html#bpy.app.version>
        bpy.app.background => pub is_blender_background() -> Result<bool>
    }
    {
        /// Get <https://docs.blender.org/api/latest/bpy.app.html#bpy.app.binary_path>
        bpy.app.binary_path => pub blender_binary_path() -> Result<String>
    }
    {
        /// Set <https://docs.blender.org/api/latest/bpy.app.html#bpy.app.binary_path>
        bpy.app.binary_path = pub set_blender_binary_path(path: &str)
    }
}

// Private
bind_python! {
    {
        /// Get <https://docs.blender.org/api/latest/bpy.app.html#bpy.app.version>
        bpy.app.version => pub(super) _bpy_version() -> Result<[u8; 3]>
    }
    {
        /// Call <https://docs.blender.org/api/current/bpy.ops.wm.html#bpy.ops.wm.open_mainfile>
        bpy.ops.wm.open_mainfile() => pub(super) open_mainfile(filepath: &str)
    }
    {
        /// Call <https://docs.blender.org/api/current/bpy.ops.wm.html#bpy.ops.wm.save_mainfile>
        bpy.ops.wm.save_mainfile() => pub(super) save_mainfile(filepath: &str)
    }
}
