use crate::macros::*;

type BlenderObject = isize;

pub mod app {
    use super::*;
    bind_python! {
        {
            /// Get <https://docs.blender.org/api/latest/bpy.app.html#bpy.app.version>
            bpy.app.background => pub background() -> Result<bool>
        }
        {
            /// Get <https://docs.blender.org/api/latest/bpy.app.html#bpy.app.binary_path>
            bpy.app.binary_path => pub binary_path() -> Result<String>
        }
        {
            /// Set <https://docs.blender.org/api/latest/bpy.app.html#bpy.app.binary_path>
            bpy.app.binary_path = pub set_binary_path(path: &str)
        }
        {
            /// Get <https://docs.blender.org/api/latest/bpy.app.html#bpy.app.version>
            bpy.app.version => pub(crate) version() -> Result<[u8; 3]>
        }
    }
}

pub mod context {
    use super::*;
    bind_python! {
        // context
        {
            /// https://docs.blender.org/api/latest/bpy.context.html#bpy.context.mode
            bpy.context.mode => pub mode() -> Result<Vec<BlenderObject>>
        }
        {
            /// https://docs.blender.org/api/latest/bpy.context.html#bpy.context.selectable_objects
            bpy.context.selectable_objects => pub selectable_objects() -> Result<Vec<BlenderObject>>
        }
        {
            /// <https://docs.blender.org/api/latest/bpy.context.html#bpy.context.selected_objects>
            bpy.context.selected_objects => pub selected_objects() -> Result<Vec<BlenderObject>>
        }
        {
            /// <https://docs.blender.org/api/latest/bpy.context.html#bpy.context.editable_objects>
            bpy.context.editable_objects => pub editable_objects() -> Result<Vec<BlenderObject>>
        }
        {
            /// <https://docs.blender.org/api/latest/bpy.context.html#bpy.context.selected_editable_objects>
            bpy.context.selected_editable_objects => pub selected_editable_objects() -> Result<Vec<BlenderObject>>
        }
        {
            /// <https://docs.blender.org/api/latest/bpy.context.html#bpy.context.active_object>
            bpy.context.active_object => pub active_object() -> Result<BlenderObject>
        }
    }
}

pub mod ops {
    use super::*;
    bind_python! {
        {
            /// Call <https://docs.blender.org/api/latest/bpy.ops.wm.html#bpy.ops.wm.read_factory_settings>
            bpy.ops.wm.read_factory_settings() => pub(crate) read_factory_settings(use_empty: bool)
        }
        {
            /// Call <https://docs.blender.org/api/current/bpy.ops.wm.html#bpy.ops.wm.open_mainfile>
            bpy.ops.wm.open_mainfile() => pub(crate) open_mainfile(filepath: &str)
        }
        {
            /// Call <https://docs.blender.org/api/current/bpy.ops.wm.html#bpy.ops.wm.save_mainfile>
            bpy.ops.wm.save_mainfile() => pub(crate) save_mainfile(filepath: &str)
        }
    }
}
