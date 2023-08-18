//! Bindings for [`bpy.ops`](https://docs.blender.org/api/latest/bpy.ops.html).
use super::*;

// /// <https://docs.blender.org/api/latest/bpy.ops.action.html>
// pub mod action {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.anim.html>
// pub mod anim {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.armature.html>
// pub mod armature {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.asset.html>
pub mod asset {
    use super::*;

    bind_python! {
        { with_gil::assign_action as pub assign_action() }
        { with_gil::bundle_install as pub bundle_install(asset_library_ref: &str, filepath: &Path) }
        { with_gil::catalog_delete as pub catalog_delete(catalog_id: &str) }
        { with_gil::catalog_new as pub catalog_new(parent_path: &str) }
        { with_gil::catalog_redo as pub catalog_redo() }
        { with_gil::catalog_undo as pub catalog_undo() }
        { with_gil::catalog_undo_push as pub catalog_undo_push() }
        { with_gil::catalogs_save as pub catalogs_save() }
        { with_gil::clear as pub clear(set_fake_user: bool) }
        { with_gil::library_refresh as pub library_refresh() }
        { with_gil::mark as pub mark() }
        { with_gil::open_containing_blend_file as pub open_containing_blend_file() }
        { with_gil::tag_add as pub tag_add() }
        { with_gil::tag_remove as pub tag_remove() }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.asset.assign_action() => pub fn assign_action(py: Python) }
        bind_python! { bpy.ops.asset.bundle_install() => pub fn bundle_install(py: Python, asset_library_ref: &str, filepath: &Path) }
        bind_python! { bpy.ops.asset.catalog_delete() => pub fn catalog_delete(py: Python, catalog_id: &str) }
        bind_python! { bpy.ops.asset.catalog_new() => pub fn catalog_new(py: Python, parent_path: &str) }
        bind_python! { bpy.ops.asset.catalog_redo() => pub fn catalog_redo(py: Python) }
        bind_python! { bpy.ops.asset.catalog_undo() => pub fn catalog_undo(py: Python) }
        bind_python! { bpy.ops.asset.catalog_undo_push() => pub fn catalog_undo_push(py: Python) }
        bind_python! { bpy.ops.asset.catalogs_save() => pub fn catalogs_save(py: Python) }
        bind_python! { bpy.ops.asset.clear() => pub fn clear(py: Python, set_fake_user: bool) }
        bind_python! { bpy.ops.asset.library_refresh() => pub fn library_refresh(py: Python) }
        bind_python! { bpy.ops.asset.mark() => pub fn mark(py: Python) }
        bind_python! { bpy.ops.asset.open_containing_blend_file() => pub fn open_containing_blend_file(py: Python) }
        bind_python! { bpy.ops.asset.tag_add() => pub fn tag_add(py: Python) }
        bind_python! { bpy.ops.asset.tag_remove() => pub fn tag_remove(py: Python) }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.boid.html>
// pub mod boid {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.brush.html>
// pub mod brush {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.buttons.html>
// pub mod buttons {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.cachefile.html>
// pub mod cachefile {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.camera.html>
// pub mod camera {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.clip.html>
// pub mod clip {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.cloth.html>
// pub mod cloth {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.collection.html>
pub mod collection {
    use super::*;

    bind_python! {
        { with_gil::create as pub create(name: &str) }
        { with_gil::objects_add_active as pub objects_add_active(collection: &str) }
        { with_gil::objects_remove as pub objects_remove(collection: &str) }
        { with_gil::objects_remove_active as pub objects_remove_active(collection: &str) }
        { with_gil::objects_remove_all as pub objects_remove_all() }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.collection.create() => pub fn create(py: Python, name: &str) }
        bind_python! { bpy.ops.collection.objects_add_active() => pub fn objects_add_active(py: Python, collection: &str) }
        bind_python! { bpy.ops.collection.objects_remove() => pub fn objects_remove(py: Python, collection: &str) }
        bind_python! { bpy.ops.collection.objects_remove_active() => pub fn objects_remove_active(py: Python, collection: &str) }
        bind_python! { bpy.ops.collection.objects_remove_all() => pub fn objects_remove_all(py: Python) }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.console.html>
// pub mod console {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.constraint.html>
// pub mod constraint {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.curve.html>
pub mod curve {
    use super::*;

    bind_python! {
        { with_gil::cyclic_toggle as pub cyclic_toggle(direction: &str) }
        { with_gil::de_select_first as pub de_select_first() }
        { with_gil::de_select_last as pub de_select_last() }
        { with_gil::decimate as pub decimate(ratio: f32) }
        { with_gil::delete as pub delete(r#type: &str) }
        { with_gil::dissolve_verts as pub dissolve_verts() }
        { with_gil::duplicate as pub duplicate() }
        { with_gil::extrude as pub extrude(mode: &str) }
        { with_gil::handle_type_set as pub handle_type_set(r#type: &str) }
        { with_gil::hide as pub hide(unselected: bool) }
        { with_gil::make_segment as pub make_segment() }
        { with_gil::match_texture_space as pub match_texture_space() }
        { with_gil::normals_make_consistent as pub normals_make_consistent(calc_length: bool) }
        { with_gil::pen as pub pen(extend: bool, deselect: bool, toggle: bool, deselect_all: bool, select_passthrough: bool, extrude_point: bool, extrude_handle: &str, delete_point: bool, insert_point: bool, move_segment: bool, select_point: bool, move_point: bool, close_spline: bool, close_spline_method: &str, toggle_vector: bool, cycle_handle_type: bool) }
        { with_gil::primitive_bezier_circle_add as pub primitive_bezier_circle_add(radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::primitive_bezier_curve_add as pub primitive_bezier_curve_add(radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::primitive_nurbs_circle_add as pub primitive_nurbs_circle_add(radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::primitive_nurbs_curve_add as pub primitive_nurbs_curve_add(radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::primitive_nurbs_path_add as pub primitive_nurbs_path_add(radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::radius_set as pub radius_set(radius: f32) }
        { with_gil::reveal as pub reveal(select: bool) }
        { with_gil::select_all as pub select_all(action: &str) }
        { with_gil::select_less as pub select_less() }
        { with_gil::select_linked as pub select_linked() }
        { with_gil::select_linked_pick as pub select_linked_pick(deselect: bool) }
        { with_gil::select_more as pub select_more() }
        { with_gil::select_next as pub select_next() }
        { with_gil::select_nth as pub select_nth(skip: u32, nth: u32, offset: i32) }
        { with_gil::select_previous as pub select_previous() }
        { with_gil::select_random as pub select_random(ratio: f32, seed: u32, action: &str) }
        { with_gil::select_row as pub select_row() }
        { with_gil::select_similar as pub select_similar(r#type: &str, compare: &str, threshold: f32) }
        { with_gil::separate as pub separate(confirm: bool) }
        { with_gil::shade_flat as pub shade_flat() }
        { with_gil::shade_smooth as pub shade_smooth() }
        { with_gil::shortest_path_pick as pub shortest_path_pick() }
        { with_gil::smooth as pub smooth() }
        { with_gil::smooth_radius as pub smooth_radius() }
        { with_gil::smooth_tilt as pub smooth_tilt() }
        { with_gil::smooth_weight as pub smooth_weight() }
        { with_gil::spin as pub spin(center: [f32; 3], axis: [f32; 3]) }
        { with_gil::spline_type_set as pub spline_type_set(r#type: &str, use_handles: bool) }
        { with_gil::spline_weight_set as pub spline_weight_set(weight: f32) }
        { with_gil::split as pub split() }
        { with_gil::subdivide as pub subdivide(number_cuts: u32) }
        { with_gil::switch_direction as pub switch_direction() }
        { with_gil::tilt_clear as pub tilt_clear() }
        { with_gil::vertex_add as pub vertex_add(location: [f32; 3]) }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.curve.cyclic_toggle() => pub fn cyclic_toggle(py: Python, direction: &str) }
        bind_python! { bpy.ops.curve.de_select_first() => pub fn de_select_first(py: Python) }
        bind_python! { bpy.ops.curve.de_select_last() => pub fn de_select_last(py: Python) }
        bind_python! { bpy.ops.curve.decimate() => pub fn decimate(py: Python, ratio: f32) }
        bind_python! { bpy.ops.curve.delete() => pub fn delete(py: Python, r#type: &str) }
        bind_python! { bpy.ops.curve.dissolve_verts() => pub fn dissolve_verts(py: Python) }
        bind_python! { bpy.ops.curve.duplicate() => pub fn duplicate(py: Python) }
        bind_python! { bpy.ops.curve.extrude() => pub fn extrude(py: Python, mode: &str) }
        bind_python! { bpy.ops.curve.handle_type_set() => pub fn handle_type_set(py: Python, r#type: &str) }
        bind_python! { bpy.ops.curve.hide() => pub fn hide(py: Python, unselected: bool) }
        bind_python! { bpy.ops.curve.make_segment() => pub fn make_segment(py: Python) }
        bind_python! { bpy.ops.curve.match_texture_space() => pub fn match_texture_space(py: Python) }
        bind_python! { bpy.ops.curve.normals_make_consistent() => pub fn normals_make_consistent(py: Python, calc_length: bool) }
        bind_python! { bpy.ops.curve.pen() => pub fn pen(py: Python, extend: bool, deselect: bool, toggle: bool, deselect_all: bool, select_passthrough: bool, extrude_point: bool, extrude_handle: &str, delete_point: bool, insert_point: bool, move_segment: bool, select_point: bool, move_point: bool, close_spline: bool, close_spline_method: &str, toggle_vector: bool, cycle_handle_type: bool) }
        bind_python! { bpy.ops.curve.primitive_bezier_circle_add() => pub fn primitive_bezier_circle_add(py: Python, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.curve.primitive_bezier_curve_add() => pub fn primitive_bezier_curve_add(py: Python, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.curve.primitive_nurbs_circle_add() => pub fn primitive_nurbs_circle_add(py: Python, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.curve.primitive_nurbs_curve_add() => pub fn primitive_nurbs_curve_add(py: Python, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.curve.primitive_nurbs_path_add() => pub fn primitive_nurbs_path_add(py: Python, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.curve.radius_set() => pub fn radius_set(py: Python, radius: f32) }
        bind_python! { bpy.ops.curve.reveal() => pub fn reveal(py: Python, select: bool) }
        bind_python! { bpy.ops.curve.select_all() => pub fn select_all(py: Python, action: &str) }
        bind_python! { bpy.ops.curve.select_less() => pub fn select_less(py: Python) }
        bind_python! { bpy.ops.curve.select_linked() => pub fn select_linked(py: Python) }
        bind_python! { bpy.ops.curve.select_linked_pick() => pub fn select_linked_pick(py: Python, deselect: bool) }
        bind_python! { bpy.ops.curve.select_more() => pub fn select_more(py: Python) }
        bind_python! { bpy.ops.curve.select_next() => pub fn select_next(py: Python) }
        bind_python! { bpy.ops.curve.select_nth() => pub fn select_nth(py: Python, skip: u32, nth: u32, offset: i32) }
        bind_python! { bpy.ops.curve.select_previous() => pub fn select_previous(py: Python) }
        bind_python! { bpy.ops.curve.select_random() => pub fn select_random(py: Python, ratio: f32, seed: u32, action: &str) }
        bind_python! { bpy.ops.curve.select_row() => pub fn select_row(py: Python) }
        bind_python! { bpy.ops.curve.select_similar() => pub fn select_similar(py: Python, r#type: &str, compare: &str, threshold: f32) }
        bind_python! { bpy.ops.curve.separate() => pub fn separate(py: Python, confirm: bool) }
        bind_python! { bpy.ops.curve.shade_flat() => pub fn shade_flat(py: Python) }
        bind_python! { bpy.ops.curve.shade_smooth() => pub fn shade_smooth(py: Python) }
        bind_python! { bpy.ops.curve.shortest_path_pick() => pub fn shortest_path_pick(py: Python) }
        bind_python! { bpy.ops.curve.smooth() => pub fn smooth(py: Python) }
        bind_python! { bpy.ops.curve.smooth_radius() => pub fn smooth_radius(py: Python) }
        bind_python! { bpy.ops.curve.smooth_tilt() => pub fn smooth_tilt(py: Python) }
        bind_python! { bpy.ops.curve.smooth_weight() => pub fn smooth_weight(py: Python) }
        bind_python! { bpy.ops.curve.spin() => pub fn spin(py: Python, center: [f32; 3], axis: [f32; 3]) }
        bind_python! { bpy.ops.curve.spline_type_set() => pub fn spline_type_set(py: Python, r#type: &str, use_handles: bool) }
        bind_python! { bpy.ops.curve.spline_weight_set() => pub fn spline_weight_set(py: Python, weight: f32) }
        bind_python! { bpy.ops.curve.split() => pub fn split(py: Python) }
        bind_python! { bpy.ops.curve.subdivide() => pub fn subdivide(py: Python, number_cuts: u32) }
        bind_python! { bpy.ops.curve.switch_direction() => pub fn switch_direction(py: Python) }
        bind_python! { bpy.ops.curve.tilt_clear() => pub fn tilt_clear(py: Python) }
        bind_python! { bpy.ops.curve.vertex_add() => pub fn vertex_add(py: Python, location: [f32; 3]) }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.curves.html>
// pub mod curves {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.cycles.html>
// pub mod cycles {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.dpaint.html>
// pub mod dpaint {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.ed.html>
// pub mod ed {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.export_anim.html>
pub mod export_anim {
    use super::*;

    bind_python! {
        { with_gil::fn_bvh as pub fn_bvh() -> Result<PyObject> }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.export_anim.bvh => pub fn fn_bvh(py: Python) -> Result<&PyAny> }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.export_mesh.html>
pub mod export_mesh {
    use super::*;

    bind_python! {
        { with_gil::fn_ply as pub fn_ply() -> Result<PyObject> }
        { with_gil::fn_stl as pub fn_stl() -> Result<PyObject> }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.export_mesh.ply => pub fn fn_ply(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.export_mesh.stl => pub fn fn_stl(py: Python) -> Result<&PyAny> }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.export_scene.html>
pub mod export_scene {
    use super::*;

    bind_python! {
        { with_gil::fn_fbx as pub fn_fbx() -> Result<PyObject> }
        { with_gil::fn_gltf as pub fn_gltf() -> Result<PyObject> }
        { with_gil::fn_obj as pub fn_obj() -> Result<PyObject> }
        { with_gil::fn_x3d as pub fn_x3d() -> Result<PyObject> }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.export_scene.fbx => pub fn fn_fbx(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.export_scene.gltf => pub fn fn_gltf(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.export_scene.obj => pub fn fn_obj(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.export_scene.x3d => pub fn fn_x3d(py: Python) -> Result<&PyAny> }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.file.html>
// pub mod file {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.fluid.html>
// pub mod fluid {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.font.html>
// pub mod font {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.geometry.html>
// pub mod geometry {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.gizmogroup.html>
// pub mod gizmogroup {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.gpencil.html>
// pub mod gpencil {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.graph.html>
// pub mod graph {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.image.html>
pub mod image {
    use super::*;

    bind_python! {
        { with_gil::add_render_slot as pub add_render_slot() }
        { with_gil::change_frame as pub change_frame(frame: u32) }
        { with_gil::clear_render_border as pub clear_render_border() }
        { with_gil::clear_render_slot as pub clear_render_slot() }
        { with_gil::clipboard_copy as pub clipboard_copy() }
        { with_gil::clipboard_paste as pub clipboard_paste() }
        { with_gil::curves_point_set as pub curves_point_set(point: &str, size: u32) }
        { with_gil::cycle_render_slot as pub cycle_render_slot(reverse: bool) }
        { with_gil::external_edit as pub external_edit(filepath: &Path) }
        { with_gil::file_browse as pub file_browse(filepath: &Path) }
        { with_gil::flip as pub flip(use_flip_x: bool, use_flip_y: bool) }
        { with_gil::invert as pub invert(invert_r: bool, invert_g: bool, invert_b: bool, invert_a: bool) }
        { with_gil::match_movie_length as pub match_movie_length() }
        { with_gil::new as pub new(name: &str, width: u32, height: u32, color: [f32; 4], alpha: bool, generated_type: &str, float: bool, use_stereo_3d: bool, tiled: bool) }
        { with_gil::pack as pub pack() }
        { with_gil::project_apply as pub project_apply() }
        { with_gil::project_edit as pub project_edit() }
        { with_gil::read_viewlayers as pub read_viewlayers() }
        { with_gil::reload as pub reload() }
        { with_gil::remove_render_slot as pub remove_render_slot() }
        { with_gil::render_border as pub render_border(xmin: i32, xmax: i32, ymin: i32, ymax: i32, wait_for_input: bool) }
        { with_gil::replace as pub replace(filepath: &Path) }
        { with_gil::resize as pub resize(size: [u32; 2]) }
        { with_gil::sample as pub sample(size: u32) }
        { with_gil::sample_line as pub sample_line(xstart: i32, xend: i32, ystart: i32, yend: i32, flip: bool, cursor: u32) }
        { with_gil::save as pub save() }
        { with_gil::save_all_modified as pub save_all_modified() }
        { with_gil::save_as as pub save_as(save_as_render: bool, copy: bool, allow_path_tokens: bool, filepath: &Path) }
        { with_gil::save_sequence as pub save_sequence() }
        { with_gil::tile_add as pub tile_add(number: u32, count: u32, label: &str, fill: bool, color: [f32; 4], generated_type: &str, width: u32, height: u32, float: bool, alpha: bool) }
        { with_gil::tile_fill as pub tile_fill(color: [f32; 4], generated_type: &str, width: u32, height: u32, float: bool, alpha: bool) }
        { with_gil::tile_remove as pub tile_remove() }
        { with_gil::unpack as pub unpack(method: &str, id: &str) }
        { with_gil::view_all as pub view_all(fit_view: bool) }
        { with_gil::view_center_cursor as pub view_center_cursor() }
        { with_gil::view_cursor_center as pub view_cursor_center(fit_view: bool) }
        { with_gil::view_ndof as pub view_ndof() }
        { with_gil::view_pan as pub view_pan(offset: [f32; 2]) }
        { with_gil::view_selected as pub view_selected() }
        { with_gil::view_zoom as pub view_zoom(factor: f32, use_cursor_init: bool) }
        { with_gil::view_zoom_border as pub view_zoom_border(xmin: i32, xmax: i32, ymin: i32, ymax: i32, wait_for_input: bool, zoom_out: bool) }
        { with_gil::view_zoom_in as pub view_zoom_in(location: [f32; 2]) }
        { with_gil::view_zoom_out as pub view_zoom_out(location: [f32; 2]) }
        { with_gil::view_zoom_ratio as pub view_zoom_ratio(ratio: f32) }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.image.add_render_slot() => pub fn add_render_slot(py: Python) }
        bind_python! { bpy.ops.image.change_frame() => pub fn change_frame(py: Python, frame: u32) }
        bind_python! { bpy.ops.image.clear_render_border() => pub fn clear_render_border(py: Python) }
        bind_python! { bpy.ops.image.clear_render_slot() => pub fn clear_render_slot(py: Python) }
        bind_python! { bpy.ops.image.clipboard_copy() => pub fn clipboard_copy(py: Python) }
        bind_python! { bpy.ops.image.clipboard_paste() => pub fn clipboard_paste(py: Python) }
        bind_python! { bpy.ops.image.curves_point_set() => pub fn curves_point_set(py: Python, point: &str, size: u32) }
        bind_python! { bpy.ops.image.cycle_render_slot() => pub fn cycle_render_slot(py: Python, reverse: bool) }
        bind_python! { bpy.ops.image.external_edit() => pub fn external_edit(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.image.file_browse() => pub fn file_browse(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.image.flip() => pub fn flip(py: Python, use_flip_x: bool, use_flip_y: bool) }
        bind_python! { bpy.ops.image.invert() => pub fn invert(py: Python, invert_r: bool, invert_g: bool, invert_b: bool, invert_a: bool) }
        bind_python! { bpy.ops.image.match_movie_length() => pub fn match_movie_length(py: Python) }
        bind_python! { bpy.ops.image.new() => pub fn new(py: Python, name: &str, width: u32, height: u32, color: [f32; 4], alpha: bool, generated_type: &str, float: bool, use_stereo_3d: bool, tiled: bool) }
        bind_python! { bpy.ops.image.pack() => pub fn pack(py: Python) }
        bind_python! { bpy.ops.image.project_apply() => pub fn project_apply(py: Python) }
        bind_python! { bpy.ops.image.project_edit() => pub fn project_edit(py: Python) }
        bind_python! { bpy.ops.image.read_viewlayers() => pub fn read_viewlayers(py: Python) }
        bind_python! { bpy.ops.image.reload() => pub fn reload(py: Python) }
        bind_python! { bpy.ops.image.remove_render_slot() => pub fn remove_render_slot(py: Python) }
        bind_python! { bpy.ops.image.render_border() => pub fn render_border(py: Python, xmin: i32, xmax: i32, ymin: i32, ymax: i32, wait_for_input: bool) }
        bind_python! { bpy.ops.image.replace() => pub fn replace(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.image.resize() => pub fn resize(py: Python, size: [u32; 2]) }
        bind_python! { bpy.ops.image.sample() => pub fn sample(py: Python, size: u32) }
        bind_python! { bpy.ops.image.sample_line() => pub fn sample_line(py: Python, xstart: i32, xend: i32, ystart: i32, yend: i32, flip: bool, cursor: u32) }
        bind_python! { bpy.ops.image.save() => pub fn save(py: Python) }
        bind_python! { bpy.ops.image.save_all_modified() => pub fn save_all_modified(py: Python) }
        bind_python! { bpy.ops.image.save_as() => pub fn save_as(py: Python, save_as_render: bool, copy: bool, allow_path_tokens: bool, filepath: &Path) }
        bind_python! { bpy.ops.image.save_sequence() => pub fn save_sequence(py: Python) }
        bind_python! { bpy.ops.image.tile_add() => pub fn tile_add(py: Python, number: u32, count: u32, label: &str, fill: bool, color: [f32; 4], generated_type: &str, width: u32, height: u32, float: bool, alpha: bool) }
        bind_python! { bpy.ops.image.tile_fill() => pub fn tile_fill(py: Python, color: [f32; 4], generated_type: &str, width: u32, height: u32, float: bool, alpha: bool) }
        bind_python! { bpy.ops.image.tile_remove() => pub fn tile_remove(py: Python) }
        bind_python! { bpy.ops.image.unpack() => pub fn unpack(py: Python, method: &str, id: &str) }
        bind_python! { bpy.ops.image.view_all() => pub fn view_all(py: Python, fit_view: bool) }
        bind_python! { bpy.ops.image.view_center_cursor() => pub fn view_center_cursor(py: Python) }
        bind_python! { bpy.ops.image.view_cursor_center() => pub fn view_cursor_center(py: Python, fit_view: bool) }
        bind_python! { bpy.ops.image.view_ndof() => pub fn view_ndof(py: Python) }
        bind_python! { bpy.ops.image.view_pan() => pub fn view_pan(py: Python, offset: [f32; 2]) }
        bind_python! { bpy.ops.image.view_selected() => pub fn view_selected(py: Python) }
        bind_python! { bpy.ops.image.view_zoom() => pub fn view_zoom(py: Python, factor: f32, use_cursor_init: bool) }
        bind_python! { bpy.ops.image.view_zoom_border() => pub fn view_zoom_border(py: Python, xmin: i32, xmax: i32, ymin: i32, ymax: i32, wait_for_input: bool, zoom_out: bool) }
        bind_python! { bpy.ops.image.view_zoom_in() => pub fn view_zoom_in(py: Python, location: [f32; 2]) }
        bind_python! { bpy.ops.image.view_zoom_out() => pub fn view_zoom_out(py: Python, location: [f32; 2]) }
        bind_python! { bpy.ops.image.view_zoom_ratio() => pub fn view_zoom_ratio(py: Python, ratio: f32) }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.import_anim.html>
pub mod import_anim {
    use super::*;

    bind_python! {
        { with_gil::fn_bvh as pub fn_bvh() -> Result<PyObject> }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.import_anim.bvh => pub fn fn_bvh(py: Python) -> Result<&PyAny> }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.import_curve.html>
pub mod import_curve {
    use super::*;

    bind_python! {
        { with_gil::fn_svg as pub fn_svg() -> Result<PyObject> }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.import_curve.svg => pub fn fn_svg(py: Python) -> Result<&PyAny> }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.import_mesh.html>
pub mod import_mesh {
    use super::*;

    bind_python! {
        { with_gil::fn_ply as pub fn_ply() -> Result<PyObject> }
        { with_gil::fn_stl as pub fn_stl() -> Result<PyObject> }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.import_mesh.ply => pub fn fn_ply(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.import_mesh.stl => pub fn fn_stl(py: Python) -> Result<&PyAny> }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.import_scene.html>
pub mod import_scene {
    use super::*;

    bind_python! {
        { with_gil::fn_fbx as pub fn_fbx() -> Result<PyObject> }
        { with_gil::fn_gltf as pub fn_gltf() -> Result<PyObject> }
        { with_gil::fn_obj as pub fn_obj() -> Result<PyObject> }
        { with_gil::fn_x3d as pub fn_x3d() -> Result<PyObject> }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.import_scene.fbx => pub fn fn_fbx(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.import_scene.gltf => pub fn fn_gltf(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.import_scene.obj => pub fn fn_obj(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.import_scene.x3d => pub fn fn_x3d(py: Python) -> Result<&PyAny> }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.info.html>
// pub mod info {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.lattice.html>
// pub mod lattice {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.marker.html>
// pub mod marker {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.mask.html>
// pub mod mask {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.material.html>
pub mod material {
    use super::*;

    bind_python! {
        { with_gil::copy as pub copy() }
        { with_gil::new as pub new() }
        { with_gil::paste as pub paste() }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.material.copy() => pub fn copy(py: Python) }
        bind_python! { bpy.ops.material.new() => pub fn new(py: Python) }
        bind_python! { bpy.ops.material.paste() => pub fn paste(py: Python) }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.mball.html>
pub mod mball {
    use super::*;

    bind_python! {
        { with_gil::delete_metaelems as pub delete_metaelems(confirm: bool) }
        { with_gil::duplicate_metaelems as pub duplicate_metaelems() }
        { with_gil::hide_metaelems as pub hide_metaelems(unselected: bool) }
        { with_gil::reveal_metaelems as pub reveal_metaelems(select: bool) }
        { with_gil::select_all as pub select_all(action: &str) }
        { with_gil::select_random_metaelems as pub select_random_metaelems(ratio: f32, seed: u32, action: &str) }
        { with_gil::select_similar as pub select_similar(r#type: &str, threshold: f32) }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.mball.delete_metaelems() => pub fn delete_metaelems(py: Python, confirm: bool) }
        bind_python! { bpy.ops.mball.duplicate_metaelems() => pub fn duplicate_metaelems(py: Python) }
        bind_python! { bpy.ops.mball.hide_metaelems() => pub fn hide_metaelems(py: Python, unselected: bool) }
        bind_python! { bpy.ops.mball.reveal_metaelems() => pub fn reveal_metaelems(py: Python, select: bool) }
        bind_python! { bpy.ops.mball.select_all() => pub fn select_all(py: Python, action: &str) }
        bind_python! { bpy.ops.mball.select_random_metaelems() => pub fn select_random_metaelems(py: Python, ratio: f32, seed: u32, action: &str) }
        bind_python! { bpy.ops.mball.select_similar() => pub fn select_similar(py: Python, r#type: &str, threshold: f32) }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.mesh.html>
pub mod mesh {
    use super::*;

    bind_python! {
        { with_gil::attribute_set as pub attribute_set(value_float: f32, value_float_vector_2d: [f32; 2], value_float_vector_3d: [f32; 3], value_int: i32, value_int_vector_2d: [u32; 2], value_color: [f32; 4], value_bool: bool) }
        { with_gil::average_normals as pub average_normals(average_type: &str, weight: u32, threshold: f32) }
        { with_gil::beautify_fill as pub beautify_fill(angle_limit: f32) }
        { with_gil::bevel as pub bevel(offset_type: &str, offset: f32, profile_type: &str, offset_pct: f32, segments: u32, profile: f32, affect: &str, clamp_overlap: bool, loop_slide: bool, mark_seam: bool, mark_sharp: bool, material: i32, harden_normals: bool, face_strength_mode: &str, miter_outer: &str, miter_inner: &str, spread: f32, vmesh_method: &str, release_confirm: bool) }
        { with_gil::bisect as pub bisect(plane_co: [f32; 3], plane_no: [f32; 3], use_fill: bool, clear_inner: bool, clear_outer: bool, threshold: f32, xstart: i32, xend: i32, ystart: i32, yend: i32, flip: bool, cursor: u32) }
        { with_gil::blend_from_shape as pub blend_from_shape(shape: &str, blend: f32, add: bool) }
        { with_gil::bridge_edge_loops as pub bridge_edge_loops(r#type: &str, use_merge: bool, merge_factor: f32, twist_offset: i32, number_cuts: i32, interpolation: &str, smoothness: f32, profile_shape_factor: f32, profile_shape: &str) }
        { with_gil::colors_reverse as pub colors_reverse() }
        { with_gil::colors_rotate as pub colors_rotate(use_ccw: bool) }
        { with_gil::customdata_bevel_weight_edge_add as pub customdata_bevel_weight_edge_add() }
        { with_gil::customdata_bevel_weight_edge_clear as pub customdata_bevel_weight_edge_clear() }
        { with_gil::customdata_bevel_weight_vertex_add as pub customdata_bevel_weight_vertex_add() }
        { with_gil::customdata_bevel_weight_vertex_clear as pub customdata_bevel_weight_vertex_clear() }
        { with_gil::customdata_crease_edge_add as pub customdata_crease_edge_add() }
        { with_gil::customdata_crease_edge_clear as pub customdata_crease_edge_clear() }
        { with_gil::customdata_crease_vertex_add as pub customdata_crease_vertex_add() }
        { with_gil::customdata_crease_vertex_clear as pub customdata_crease_vertex_clear() }
        { with_gil::customdata_custom_splitnormals_add as pub customdata_custom_splitnormals_add() }
        { with_gil::customdata_custom_splitnormals_clear as pub customdata_custom_splitnormals_clear() }
        { with_gil::customdata_mask_clear as pub customdata_mask_clear() }
        { with_gil::customdata_skin_add as pub customdata_skin_add() }
        { with_gil::customdata_skin_clear as pub customdata_skin_clear() }
        { with_gil::decimate as pub decimate(ratio: f32, use_vertex_group: bool, vertex_group_factor: f32, invert_vertex_group: bool, use_symmetry: bool, symmetry_axis: &str) }
        { with_gil::delete as pub delete(r#type: &str) }
        { with_gil::delete_edgeloop as pub delete_edgeloop(use_face_split: bool) }
        { with_gil::delete_loose as pub delete_loose(use_verts: bool, use_edges: bool, use_faces: bool) }
        { with_gil::dissolve_degenerate as pub dissolve_degenerate(threshold: f32) }
        { with_gil::dissolve_edges as pub dissolve_edges(use_verts: bool, use_face_split: bool) }
        { with_gil::dissolve_faces as pub dissolve_faces(use_verts: bool) }
        { with_gil::dissolve_limited as pub dissolve_limited(angle_limit: f32, use_dissolve_boundaries: bool, delimit: HashSet<String>) }
        { with_gil::dissolve_mode as pub dissolve_mode(use_verts: bool, use_face_split: bool, use_boundary_tear: bool) }
        { with_gil::dissolve_verts as pub dissolve_verts(use_face_split: bool, use_boundary_tear: bool) }
        { with_gil::dupli_extrude_cursor as pub dupli_extrude_cursor(rotate_source: bool) }
        { with_gil::duplicate as pub duplicate(mode: u32) }
        { with_gil::edge_collapse as pub edge_collapse() }
        { with_gil::edge_face_add as pub edge_face_add() }
        { with_gil::edge_rotate as pub edge_rotate(use_ccw: bool) }
        { with_gil::edge_split as pub edge_split(r#type: &str) }
        { with_gil::edgering_select as pub edgering_select(extend: bool, deselect: bool, toggle: bool, ring: bool) }
        { with_gil::edges_select_sharp as pub edges_select_sharp(sharpness: f32) }
        { with_gil::extrude_context as pub extrude_context(use_normal_flip: bool, use_dissolve_ortho_edges: bool, mirror: bool) }
        { with_gil::extrude_edges_indiv as pub extrude_edges_indiv(use_normal_flip: bool, mirror: bool) }
        { with_gil::extrude_faces_indiv as pub extrude_faces_indiv(mirror: bool) }
        { with_gil::extrude_region as pub extrude_region(use_normal_flip: bool, use_dissolve_ortho_edges: bool, mirror: bool) }
        { with_gil::extrude_repeat as pub extrude_repeat(steps: u32, offset: [f32; 3], scale_offset: f32) }
        { with_gil::extrude_verts_indiv as pub extrude_verts_indiv(mirror: bool) }
        { with_gil::face_make_planar as pub face_make_planar(factor: f32, repeat: u32) }
        { with_gil::face_set_extract as pub face_set_extract(add_boundary_loop: bool, smooth_iterations: u32, apply_shrinkwrap: bool, add_solidify: bool) }
        { with_gil::face_split_by_edges as pub face_split_by_edges() }
        { with_gil::faces_mirror_uv as pub faces_mirror_uv(direction: &str, precision: u32) }
        { with_gil::faces_select_linked_flat as pub faces_select_linked_flat(sharpness: f32) }
        { with_gil::faces_shade_flat as pub faces_shade_flat() }
        { with_gil::faces_shade_smooth as pub faces_shade_smooth() }
        { with_gil::fill as pub fill(use_beauty: bool) }
        { with_gil::fill_grid as pub fill_grid(span: u32, offset: i32, use_interp_simple: bool) }
        { with_gil::fill_holes as pub fill_holes(sides: u32) }
        { with_gil::flip_normals as pub flip_normals(only_clnors: bool) }
        { with_gil::flip_quad_tessellation as pub flip_quad_tessellation() }
        { with_gil::hide as pub hide(unselected: bool) }
        { with_gil::inset as pub inset(use_boundary: bool, use_even_offset: bool, use_relative_offset: bool, use_edge_rail: bool, thickness: f32, depth: f32, use_outset: bool, use_select_inset: bool, use_individual: bool, use_interpolate: bool, release_confirm: bool) }
        { with_gil::intersect as pub intersect(mode: &str, separate_mode: &str, threshold: f32, solver: &str) }
        { with_gil::intersect_boolean as pub intersect_boolean(operation: &str, use_swap: bool, use_self: bool, threshold: f32, solver: &str) }
        { with_gil::knife_project as pub knife_project(cut_through: bool) }
        { with_gil::knife_tool as pub knife_tool(use_occlude_geometry: bool, only_selected: bool, xray: bool, visible_measurements: &str, angle_snapping: &str, angle_snapping_increment: f32, wait_for_input: bool) }
        { with_gil::loop_multi_select as pub loop_multi_select(ring: bool) }
        { with_gil::loop_select as pub loop_select(extend: bool, deselect: bool, toggle: bool, ring: bool) }
        { with_gil::loop_to_region as pub loop_to_region(select_bigger: bool) }
        { with_gil::loopcut as pub loopcut(number_cuts: u32, smoothness: f32, falloff: &str, object_index: i32, edge_index: i32, mesh_select_mode_init: [bool; 3]) }
        { with_gil::mark_freestyle_edge as pub mark_freestyle_edge(clear: bool) }
        { with_gil::mark_freestyle_face as pub mark_freestyle_face(clear: bool) }
        { with_gil::mark_seam as pub mark_seam(clear: bool) }
        { with_gil::mark_sharp as pub mark_sharp(clear: bool, use_verts: bool) }
        { with_gil::merge as pub merge(r#type: &str, uvs: bool) }
        { with_gil::merge_normals as pub merge_normals() }
        { with_gil::mod_weighted_strength as pub mod_weighted_strength(set: bool, face_strength: &str) }
        { with_gil::normals_make_consistent as pub normals_make_consistent(inside: bool) }
        { with_gil::normals_tools as pub normals_tools(mode: &str, absolute: bool) }
        { with_gil::offset_edge_loops as pub offset_edge_loops(use_cap_endpoint: bool) }
        { with_gil::paint_mask_extract as pub paint_mask_extract(mask_threshold: f32, add_boundary_loop: bool, smooth_iterations: u32, apply_shrinkwrap: bool, add_solidify: bool) }
        { with_gil::paint_mask_slice as pub paint_mask_slice(mask_threshold: f32, fill_holes: bool, new_object: bool) }
        { with_gil::point_normals as pub point_normals(mode: &str, invert: bool, align: bool, target_location: [f32; 3], spherize: bool, spherize_strength: f32) }
        { with_gil::poke as pub poke(offset: f32, use_relative_offset: bool, center_mode: &str) }
        { with_gil::polybuild_delete_at_cursor as pub polybuild_delete_at_cursor(mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::polybuild_dissolve_at_cursor as pub polybuild_dissolve_at_cursor() }
        { with_gil::polybuild_face_at_cursor as pub polybuild_face_at_cursor(create_quads: bool, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::polybuild_split_at_cursor as pub polybuild_split_at_cursor(mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::polybuild_transform_at_cursor as pub polybuild_transform_at_cursor(mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::primitive_circle_add as pub primitive_circle_add(vertices: u32, radius: f32, fill_type: &str, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::primitive_cone_add as pub primitive_cone_add(vertices: u32, radius1: f32, radius2: f32, depth: f32, end_fill_type: &str, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::primitive_cube_add as pub primitive_cube_add(size: f32, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::primitive_cube_add_gizmo as pub primitive_cube_add_gizmo(calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3], matrix: ([f32; 4], [f32; 4], [f32; 4], [f32; 4])) }
        { with_gil::primitive_cylinder_add as pub primitive_cylinder_add(vertices: u32, radius: f32, depth: f32, end_fill_type: &str, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::primitive_grid_add as pub primitive_grid_add(x_subdivisions: u32, y_subdivisions: u32, size: f32, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::primitive_ico_sphere_add as pub primitive_ico_sphere_add(subdivisions: u32, radius: f32, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::primitive_monkey_add as pub primitive_monkey_add(size: f32, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::primitive_plane_add as pub primitive_plane_add(size: f32, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::primitive_torus_add as pub primitive_torus_add(align: Alignment, location: [f32; 3], rotation: [f32; 3], major_segments: u32, minor_segments: u32, mode: &str, major_radius: f32, minor_radius: f32, abso_major_rad: f32, abso_minor_rad: f32, generate_uvs: bool) }
        { with_gil::primitive_uv_sphere_add as pub primitive_uv_sphere_add(segments: u32, ring_count: u32, radius: f32, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::quads_convert_to_tris as pub quads_convert_to_tris(quad_method: &str, ngon_method: &str) }
        { with_gil::region_to_loop as pub region_to_loop() }
        { with_gil::remove_doubles as pub remove_doubles(threshold: f32, use_unselected: bool, use_sharp_edge_from_normals: bool) }
        { with_gil::reveal as pub reveal(select: bool) }
        { with_gil::rip as pub rip(mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, release_confirm: bool, use_accurate: bool, use_fill: bool) }
        { with_gil::rip_edge as pub rip_edge(mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::screw as pub screw(steps: u32, turns: u32, center: [f32; 3], axis: [f32; 3]) }
        { with_gil::select_all as pub select_all(action: &str) }
        { with_gil::select_axis as pub select_axis(orientation: &str, sign: &str, axis: &str, threshold: f32) }
        { with_gil::select_face_by_sides as pub select_face_by_sides(number: u32, r#type: &str, extend: bool) }
        { with_gil::select_interior_faces as pub select_interior_faces() }
        { with_gil::select_less as pub select_less(use_face_step: bool) }
        { with_gil::select_linked as pub select_linked(delimit: HashSet<String>) }
        { with_gil::select_linked_pick as pub select_linked_pick(deselect: bool, delimit: HashSet<String>, object_index: i32, index: i32) }
        { with_gil::select_loose as pub select_loose(extend: bool) }
        { with_gil::select_mirror as pub select_mirror(axis: HashSet<String>, extend: bool) }
        { with_gil::select_mode as pub select_mode(use_extend: bool, use_expand: bool, r#type: MeshSelectMode, action: &str) }
        { with_gil::select_more as pub select_more(use_face_step: bool) }
        { with_gil::select_next_item as pub select_next_item() }
        { with_gil::select_non_manifold as pub select_non_manifold(extend: bool, use_wire: bool, use_boundary: bool, use_multi_face: bool, use_non_contiguous: bool, use_verts: bool) }
        { with_gil::select_nth as pub select_nth(skip: u32, nth: u32, offset: i32) }
        { with_gil::select_prev_item as pub select_prev_item() }
        { with_gil::select_random as pub select_random(ratio: f32, seed: u32, action: &str) }
        { with_gil::select_similar as pub select_similar(r#type: &str, compare: &str, threshold: f32) }
        { with_gil::select_similar_region as pub select_similar_region() }
        { with_gil::select_ungrouped as pub select_ungrouped(extend: bool) }
        { with_gil::separate as pub separate(r#type: &str) }
        { with_gil::set_normals_from_faces as pub set_normals_from_faces(keep_sharp: bool) }
        { with_gil::shape_propagate_to_all as pub shape_propagate_to_all() }
        { with_gil::shortest_path_pick as pub shortest_path_pick(edge_mode: &str, use_face_step: bool, use_topology_distance: bool, use_fill: bool, skip: i32, nth: u32, offset: i32, index: i32) }
        { with_gil::shortest_path_select as pub shortest_path_select(edge_mode: &str, use_face_step: bool, use_topology_distance: bool, use_fill: bool, skip: i32, nth: u32, offset: i32) }
        { with_gil::smooth_normals as pub smooth_normals(factor: f32) }
        { with_gil::solidify as pub solidify(thickness: f32) }
        { with_gil::sort_elements as pub sort_elements(r#type: &str, elements: HashSet<String>, reverse: bool, seed: u32) }
        { with_gil::spin as pub spin(steps: u32, dupli: bool, angle: f32, use_auto_merge: bool, use_normal_flip: bool, center: [f32; 3], axis: [f32; 3]) }
        { with_gil::split as pub split() }
        { with_gil::split_normals as pub split_normals() }
        { with_gil::subdivide as pub subdivide(number_cuts: u32, smoothness: f32, ngon: bool, quadcorner: &str, fractal: f32, fractal_along_normal: f32, seed: u32) }
        { with_gil::subdivide_edgering as pub subdivide_edgering(number_cuts: u32, interpolation: &str, smoothness: f32, profile_shape_factor: f32, profile_shape: &str) }
        { with_gil::symmetrize as pub symmetrize(direction: &str, threshold: f32) }
        { with_gil::symmetry_snap as pub symmetry_snap(direction: &str, threshold: f32, factor: f32, use_center: bool) }
        { with_gil::tris_convert_to_quads as pub tris_convert_to_quads(face_threshold: f32, shape_threshold: f32, uvs: bool, vcols: bool, seam: bool, sharp: bool, materials: bool) }
        { with_gil::unsubdivide as pub unsubdivide(iterations: u32) }
        { with_gil::uv_texture_add as pub uv_texture_add() }
        { with_gil::uv_texture_remove as pub uv_texture_remove() }
        { with_gil::uvs_reverse as pub uvs_reverse() }
        { with_gil::uvs_rotate as pub uvs_rotate(use_ccw: bool) }
        { with_gil::vert_connect as pub vert_connect() }
        { with_gil::vert_connect_concave as pub vert_connect_concave() }
        { with_gil::vert_connect_nonplanar as pub vert_connect_nonplanar(angle_limit: f32) }
        { with_gil::vert_connect_path as pub vert_connect_path() }
        { with_gil::vertices_smooth as pub vertices_smooth(factor: f32, repeat: u32, xaxis: bool, yaxis: bool, zaxis: bool, wait_for_input: bool) }
        { with_gil::vertices_smooth_laplacian as pub vertices_smooth_laplacian(repeat: u32, lambda_factor: f32, lambda_border: f32, use_x: bool, use_y: bool, use_z: bool, preserve_volume: bool) }
        { with_gil::wireframe as pub wireframe(use_boundary: bool, use_even_offset: bool, use_relative_offset: bool, use_replace: bool, thickness: f32, offset: f32, use_crease: bool, crease_weight: f32) }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.mesh.attribute_set() => pub fn attribute_set(py: Python, value_float: f32, value_float_vector_2d: [f32; 2], value_float_vector_3d: [f32; 3], value_int: i32, value_int_vector_2d: [u32; 2], value_color: [f32; 4], value_bool: bool) }
        bind_python! { bpy.ops.mesh.average_normals() => pub fn average_normals(py: Python, average_type: &str, weight: u32, threshold: f32) }
        bind_python! { bpy.ops.mesh.beautify_fill() => pub fn beautify_fill(py: Python, angle_limit: f32) }
        bind_python! { bpy.ops.mesh.bevel() => pub fn bevel(py: Python, offset_type: &str, offset: f32, profile_type: &str, offset_pct: f32, segments: u32, profile: f32, affect: &str, clamp_overlap: bool, loop_slide: bool, mark_seam: bool, mark_sharp: bool, material: i32, harden_normals: bool, face_strength_mode: &str, miter_outer: &str, miter_inner: &str, spread: f32, vmesh_method: &str, release_confirm: bool) }
        bind_python! { bpy.ops.mesh.bisect() => pub fn bisect(py: Python, plane_co: [f32; 3], plane_no: [f32; 3], use_fill: bool, clear_inner: bool, clear_outer: bool, threshold: f32, xstart: i32, xend: i32, ystart: i32, yend: i32, flip: bool, cursor: u32) }
        bind_python! { bpy.ops.mesh.blend_from_shape() => pub fn blend_from_shape(py: Python, shape: &str, blend: f32, add: bool) }
        bind_python! { bpy.ops.mesh.bridge_edge_loops() => pub fn bridge_edge_loops(py: Python, r#type: &str, use_merge: bool, merge_factor: f32, twist_offset: i32, number_cuts: i32, interpolation: &str, smoothness: f32, profile_shape_factor: f32, profile_shape: &str) }
        bind_python! { bpy.ops.mesh.colors_reverse() => pub fn colors_reverse(py: Python) }
        bind_python! { bpy.ops.mesh.colors_rotate() => pub fn colors_rotate(py: Python, use_ccw: bool) }
        bind_python! { bpy.ops.mesh.customdata_bevel_weight_edge_add() => pub fn customdata_bevel_weight_edge_add(py: Python) }
        bind_python! { bpy.ops.mesh.customdata_bevel_weight_edge_clear() => pub fn customdata_bevel_weight_edge_clear(py: Python) }
        bind_python! { bpy.ops.mesh.customdata_bevel_weight_vertex_add() => pub fn customdata_bevel_weight_vertex_add(py: Python) }
        bind_python! { bpy.ops.mesh.customdata_bevel_weight_vertex_clear() => pub fn customdata_bevel_weight_vertex_clear(py: Python) }
        bind_python! { bpy.ops.mesh.customdata_crease_edge_add() => pub fn customdata_crease_edge_add(py: Python) }
        bind_python! { bpy.ops.mesh.customdata_crease_edge_clear() => pub fn customdata_crease_edge_clear(py: Python) }
        bind_python! { bpy.ops.mesh.customdata_crease_vertex_add() => pub fn customdata_crease_vertex_add(py: Python) }
        bind_python! { bpy.ops.mesh.customdata_crease_vertex_clear() => pub fn customdata_crease_vertex_clear(py: Python) }
        bind_python! { bpy.ops.mesh.customdata_custom_splitnormals_add() => pub fn customdata_custom_splitnormals_add(py: Python) }
        bind_python! { bpy.ops.mesh.customdata_custom_splitnormals_clear() => pub fn customdata_custom_splitnormals_clear(py: Python) }
        bind_python! { bpy.ops.mesh.customdata_mask_clear() => pub fn customdata_mask_clear(py: Python) }
        bind_python! { bpy.ops.mesh.customdata_skin_add() => pub fn customdata_skin_add(py: Python) }
        bind_python! { bpy.ops.mesh.customdata_skin_clear() => pub fn customdata_skin_clear(py: Python) }
        bind_python! { bpy.ops.mesh.decimate() => pub fn decimate(py: Python, ratio: f32, use_vertex_group: bool, vertex_group_factor: f32, invert_vertex_group: bool, use_symmetry: bool, symmetry_axis: &str) }
        bind_python! { bpy.ops.mesh.delete() => pub fn delete(py: Python, r#type: &str) }
        bind_python! { bpy.ops.mesh.delete_edgeloop() => pub fn delete_edgeloop(py: Python, use_face_split: bool) }
        bind_python! { bpy.ops.mesh.delete_loose() => pub fn delete_loose(py: Python, use_verts: bool, use_edges: bool, use_faces: bool) }
        bind_python! { bpy.ops.mesh.dissolve_degenerate() => pub fn dissolve_degenerate(py: Python, threshold: f32) }
        bind_python! { bpy.ops.mesh.dissolve_edges() => pub fn dissolve_edges(py: Python, use_verts: bool, use_face_split: bool) }
        bind_python! { bpy.ops.mesh.dissolve_faces() => pub fn dissolve_faces(py: Python, use_verts: bool) }
        bind_python! { bpy.ops.mesh.dissolve_limited() => pub fn dissolve_limited(py: Python, angle_limit: f32, use_dissolve_boundaries: bool, delimit: HashSet<String>) }
        bind_python! { bpy.ops.mesh.dissolve_mode() => pub fn dissolve_mode(py: Python, use_verts: bool, use_face_split: bool, use_boundary_tear: bool) }
        bind_python! { bpy.ops.mesh.dissolve_verts() => pub fn dissolve_verts(py: Python, use_face_split: bool, use_boundary_tear: bool) }
        bind_python! { bpy.ops.mesh.dupli_extrude_cursor() => pub fn dupli_extrude_cursor(py: Python, rotate_source: bool) }
        bind_python! { bpy.ops.mesh.duplicate() => pub fn duplicate(py: Python, mode: u32) }
        bind_python! { bpy.ops.mesh.edge_collapse() => pub fn edge_collapse(py: Python) }
        bind_python! { bpy.ops.mesh.edge_face_add() => pub fn edge_face_add(py: Python) }
        bind_python! { bpy.ops.mesh.edge_rotate() => pub fn edge_rotate(py: Python, use_ccw: bool) }
        bind_python! { bpy.ops.mesh.edge_split() => pub fn edge_split(py: Python, r#type: &str) }
        bind_python! { bpy.ops.mesh.edgering_select() => pub fn edgering_select(py: Python, extend: bool, deselect: bool, toggle: bool, ring: bool) }
        bind_python! { bpy.ops.mesh.edges_select_sharp() => pub fn edges_select_sharp(py: Python, sharpness: f32) }
        bind_python! { bpy.ops.mesh.extrude_context() => pub fn extrude_context(py: Python, use_normal_flip: bool, use_dissolve_ortho_edges: bool, mirror: bool) }
        bind_python! { bpy.ops.mesh.extrude_edges_indiv() => pub fn extrude_edges_indiv(py: Python, use_normal_flip: bool, mirror: bool) }
        bind_python! { bpy.ops.mesh.extrude_faces_indiv() => pub fn extrude_faces_indiv(py: Python, mirror: bool) }
        bind_python! { bpy.ops.mesh.extrude_region() => pub fn extrude_region(py: Python, use_normal_flip: bool, use_dissolve_ortho_edges: bool, mirror: bool) }
        bind_python! { bpy.ops.mesh.extrude_repeat() => pub fn extrude_repeat(py: Python, steps: u32, offset: [f32; 3], scale_offset: f32) }
        bind_python! { bpy.ops.mesh.extrude_verts_indiv() => pub fn extrude_verts_indiv(py: Python, mirror: bool) }
        bind_python! { bpy.ops.mesh.face_make_planar() => pub fn face_make_planar(py: Python, factor: f32, repeat: u32) }
        bind_python! { bpy.ops.mesh.face_set_extract() => pub fn face_set_extract(py: Python, add_boundary_loop: bool, smooth_iterations: u32, apply_shrinkwrap: bool, add_solidify: bool) }
        bind_python! { bpy.ops.mesh.face_split_by_edges() => pub fn face_split_by_edges(py: Python) }
        bind_python! { bpy.ops.mesh.faces_mirror_uv() => pub fn faces_mirror_uv(py: Python, direction: &str, precision: u32) }
        bind_python! { bpy.ops.mesh.faces_select_linked_flat() => pub fn faces_select_linked_flat(py: Python, sharpness: f32) }
        bind_python! { bpy.ops.mesh.faces_shade_flat() => pub fn faces_shade_flat(py: Python) }
        bind_python! { bpy.ops.mesh.faces_shade_smooth() => pub fn faces_shade_smooth(py: Python) }
        bind_python! { bpy.ops.mesh.fill() => pub fn fill(py: Python, use_beauty: bool) }
        bind_python! { bpy.ops.mesh.fill_grid() => pub fn fill_grid(py: Python, span: u32, offset: i32, use_interp_simple: bool) }
        bind_python! { bpy.ops.mesh.fill_holes() => pub fn fill_holes(py: Python, sides: u32) }
        bind_python! { bpy.ops.mesh.flip_normals() => pub fn flip_normals(py: Python, only_clnors: bool) }
        bind_python! { bpy.ops.mesh.flip_quad_tessellation() => pub fn flip_quad_tessellation(py: Python) }
        bind_python! { bpy.ops.mesh.hide() => pub fn hide(py: Python, unselected: bool) }
        bind_python! { bpy.ops.mesh.inset() => pub fn inset(py: Python, use_boundary: bool, use_even_offset: bool, use_relative_offset: bool, use_edge_rail: bool, thickness: f32, depth: f32, use_outset: bool, use_select_inset: bool, use_individual: bool, use_interpolate: bool, release_confirm: bool) }
        bind_python! { bpy.ops.mesh.intersect() => pub fn intersect(py: Python, mode: &str, separate_mode: &str, threshold: f32, solver: &str) }
        bind_python! { bpy.ops.mesh.intersect_boolean() => pub fn intersect_boolean(py: Python, operation: &str, use_swap: bool, use_self: bool, threshold: f32, solver: &str) }
        bind_python! { bpy.ops.mesh.knife_project() => pub fn knife_project(py: Python, cut_through: bool) }
        bind_python! { bpy.ops.mesh.knife_tool() => pub fn knife_tool(py: Python, use_occlude_geometry: bool, only_selected: bool, xray: bool, visible_measurements: &str, angle_snapping: &str, angle_snapping_increment: f32, wait_for_input: bool) }
        bind_python! { bpy.ops.mesh.loop_multi_select() => pub fn loop_multi_select(py: Python, ring: bool) }
        bind_python! { bpy.ops.mesh.loop_select() => pub fn loop_select(py: Python, extend: bool, deselect: bool, toggle: bool, ring: bool) }
        bind_python! { bpy.ops.mesh.loop_to_region() => pub fn loop_to_region(py: Python, select_bigger: bool) }
        bind_python! { bpy.ops.mesh.loopcut() => pub fn loopcut(py: Python, number_cuts: u32, smoothness: f32, falloff: &str, object_index: i32, edge_index: i32, mesh_select_mode_init: [bool; 3]) }
        bind_python! { bpy.ops.mesh.mark_freestyle_edge() => pub fn mark_freestyle_edge(py: Python, clear: bool) }
        bind_python! { bpy.ops.mesh.mark_freestyle_face() => pub fn mark_freestyle_face(py: Python, clear: bool) }
        bind_python! { bpy.ops.mesh.mark_seam() => pub fn mark_seam(py: Python, clear: bool) }
        bind_python! { bpy.ops.mesh.mark_sharp() => pub fn mark_sharp(py: Python, clear: bool, use_verts: bool) }
        bind_python! { bpy.ops.mesh.merge() => pub fn merge(py: Python, r#type: &str, uvs: bool) }
        bind_python! { bpy.ops.mesh.merge_normals() => pub fn merge_normals(py: Python) }
        bind_python! { bpy.ops.mesh.mod_weighted_strength() => pub fn mod_weighted_strength(py: Python, set: bool, face_strength: &str) }
        bind_python! { bpy.ops.mesh.normals_make_consistent() => pub fn normals_make_consistent(py: Python, inside: bool) }
        bind_python! { bpy.ops.mesh.normals_tools() => pub fn normals_tools(py: Python, mode: &str, absolute: bool) }
        bind_python! { bpy.ops.mesh.offset_edge_loops() => pub fn offset_edge_loops(py: Python, use_cap_endpoint: bool) }
        bind_python! { bpy.ops.mesh.paint_mask_extract() => pub fn paint_mask_extract(py: Python, mask_threshold: f32, add_boundary_loop: bool, smooth_iterations: u32, apply_shrinkwrap: bool, add_solidify: bool) }
        bind_python! { bpy.ops.mesh.paint_mask_slice() => pub fn paint_mask_slice(py: Python, mask_threshold: f32, fill_holes: bool, new_object: bool) }
        bind_python! { bpy.ops.mesh.point_normals() => pub fn point_normals(py: Python, mode: &str, invert: bool, align: bool, target_location: [f32; 3], spherize: bool, spherize_strength: f32) }
        bind_python! { bpy.ops.mesh.poke() => pub fn poke(py: Python, offset: f32, use_relative_offset: bool, center_mode: &str) }
        bind_python! { bpy.ops.mesh.polybuild_delete_at_cursor() => pub fn polybuild_delete_at_cursor(py: Python, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.mesh.polybuild_dissolve_at_cursor() => pub fn polybuild_dissolve_at_cursor(py: Python) }
        bind_python! { bpy.ops.mesh.polybuild_face_at_cursor() => pub fn polybuild_face_at_cursor(py: Python, create_quads: bool, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.mesh.polybuild_split_at_cursor() => pub fn polybuild_split_at_cursor(py: Python, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.mesh.polybuild_transform_at_cursor() => pub fn polybuild_transform_at_cursor(py: Python, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.mesh.primitive_circle_add() => pub fn primitive_circle_add(py: Python, vertices: u32, radius: f32, fill_type: &str, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.mesh.primitive_cone_add() => pub fn primitive_cone_add(py: Python, vertices: u32, radius1: f32, radius2: f32, depth: f32, end_fill_type: &str, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.mesh.primitive_cube_add() => pub fn primitive_cube_add(py: Python, size: f32, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.mesh.primitive_cube_add_gizmo() => pub fn primitive_cube_add_gizmo(py: Python, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3], matrix: ([f32; 4], [f32; 4], [f32; 4], [f32; 4])) }
        bind_python! { bpy.ops.mesh.primitive_cylinder_add() => pub fn primitive_cylinder_add(py: Python, vertices: u32, radius: f32, depth: f32, end_fill_type: &str, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.mesh.primitive_grid_add() => pub fn primitive_grid_add(py: Python, x_subdivisions: u32, y_subdivisions: u32, size: f32, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.mesh.primitive_ico_sphere_add() => pub fn primitive_ico_sphere_add(py: Python, subdivisions: u32, radius: f32, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.mesh.primitive_monkey_add() => pub fn primitive_monkey_add(py: Python, size: f32, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.mesh.primitive_plane_add() => pub fn primitive_plane_add(py: Python, size: f32, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.mesh.primitive_torus_add() => pub fn primitive_torus_add(py: Python, align: Alignment, location: [f32; 3], rotation: [f32; 3], major_segments: u32, minor_segments: u32, mode: &str, major_radius: f32, minor_radius: f32, abso_major_rad: f32, abso_minor_rad: f32, generate_uvs: bool) }
        bind_python! { bpy.ops.mesh.primitive_uv_sphere_add() => pub fn primitive_uv_sphere_add(py: Python, segments: u32, ring_count: u32, radius: f32, calc_uvs: bool, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.mesh.quads_convert_to_tris() => pub fn quads_convert_to_tris(py: Python, quad_method: &str, ngon_method: &str) }
        bind_python! { bpy.ops.mesh.region_to_loop() => pub fn region_to_loop(py: Python) }
        bind_python! { bpy.ops.mesh.remove_doubles() => pub fn remove_doubles(py: Python, threshold: f32, use_unselected: bool, use_sharp_edge_from_normals: bool) }
        bind_python! { bpy.ops.mesh.reveal() => pub fn reveal(py: Python, select: bool) }
        bind_python! { bpy.ops.mesh.rip() => pub fn rip(py: Python, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, release_confirm: bool, use_accurate: bool, use_fill: bool) }
        bind_python! { bpy.ops.mesh.rip_edge() => pub fn rip_edge(py: Python, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.mesh.screw() => pub fn screw(py: Python, steps: u32, turns: u32, center: [f32; 3], axis: [f32; 3]) }
        bind_python! { bpy.ops.mesh.select_all() => pub fn select_all(py: Python, action: &str) }
        bind_python! { bpy.ops.mesh.select_axis() => pub fn select_axis(py: Python, orientation: &str, sign: &str, axis: &str, threshold: f32) }
        bind_python! { bpy.ops.mesh.select_face_by_sides() => pub fn select_face_by_sides(py: Python, number: u32, r#type: &str, extend: bool) }
        bind_python! { bpy.ops.mesh.select_interior_faces() => pub fn select_interior_faces(py: Python) }
        bind_python! { bpy.ops.mesh.select_less() => pub fn select_less(py: Python, use_face_step: bool) }
        bind_python! { bpy.ops.mesh.select_linked() => pub fn select_linked(py: Python, delimit: HashSet<String>) }
        bind_python! { bpy.ops.mesh.select_linked_pick() => pub fn select_linked_pick(py: Python, deselect: bool, delimit: HashSet<String>, object_index: i32, index: i32) }
        bind_python! { bpy.ops.mesh.select_loose() => pub fn select_loose(py: Python, extend: bool) }
        bind_python! { bpy.ops.mesh.select_mirror() => pub fn select_mirror(py: Python, axis: HashSet<String>, extend: bool) }
        bind_python! { bpy.ops.mesh.select_mode() => pub fn select_mode(py: Python, use_extend: bool, use_expand: bool, r#type: MeshSelectMode, action: &str) }
        bind_python! { bpy.ops.mesh.select_more() => pub fn select_more(py: Python, use_face_step: bool) }
        bind_python! { bpy.ops.mesh.select_next_item() => pub fn select_next_item(py: Python) }
        bind_python! { bpy.ops.mesh.select_non_manifold() => pub fn select_non_manifold(py: Python, extend: bool, use_wire: bool, use_boundary: bool, use_multi_face: bool, use_non_contiguous: bool, use_verts: bool) }
        bind_python! { bpy.ops.mesh.select_nth() => pub fn select_nth(py: Python, skip: u32, nth: u32, offset: i32) }
        bind_python! { bpy.ops.mesh.select_prev_item() => pub fn select_prev_item(py: Python) }
        bind_python! { bpy.ops.mesh.select_random() => pub fn select_random(py: Python, ratio: f32, seed: u32, action: &str) }
        bind_python! { bpy.ops.mesh.select_similar() => pub fn select_similar(py: Python, r#type: &str, compare: &str, threshold: f32) }
        bind_python! { bpy.ops.mesh.select_similar_region() => pub fn select_similar_region(py: Python) }
        bind_python! { bpy.ops.mesh.select_ungrouped() => pub fn select_ungrouped(py: Python, extend: bool) }
        bind_python! { bpy.ops.mesh.separate() => pub fn separate(py: Python, r#type: &str) }
        bind_python! { bpy.ops.mesh.set_normals_from_faces() => pub fn set_normals_from_faces(py: Python, keep_sharp: bool) }
        bind_python! { bpy.ops.mesh.shape_propagate_to_all() => pub fn shape_propagate_to_all(py: Python) }
        bind_python! { bpy.ops.mesh.shortest_path_pick() => pub fn shortest_path_pick(py: Python, edge_mode: &str, use_face_step: bool, use_topology_distance: bool, use_fill: bool, skip: i32, nth: u32, offset: i32, index: i32) }
        bind_python! { bpy.ops.mesh.shortest_path_select() => pub fn shortest_path_select(py: Python, edge_mode: &str, use_face_step: bool, use_topology_distance: bool, use_fill: bool, skip: i32, nth: u32, offset: i32) }
        bind_python! { bpy.ops.mesh.smooth_normals() => pub fn smooth_normals(py: Python, factor: f32) }
        bind_python! { bpy.ops.mesh.solidify() => pub fn solidify(py: Python, thickness: f32) }
        bind_python! { bpy.ops.mesh.sort_elements() => pub fn sort_elements(py: Python, r#type: &str, elements: HashSet<String>, reverse: bool, seed: u32) }
        bind_python! { bpy.ops.mesh.spin() => pub fn spin(py: Python, steps: u32, dupli: bool, angle: f32, use_auto_merge: bool, use_normal_flip: bool, center: [f32; 3], axis: [f32; 3]) }
        bind_python! { bpy.ops.mesh.split() => pub fn split(py: Python) }
        bind_python! { bpy.ops.mesh.split_normals() => pub fn split_normals(py: Python) }
        bind_python! { bpy.ops.mesh.subdivide() => pub fn subdivide(py: Python, number_cuts: u32, smoothness: f32, ngon: bool, quadcorner: &str, fractal: f32, fractal_along_normal: f32, seed: u32) }
        bind_python! { bpy.ops.mesh.subdivide_edgering() => pub fn subdivide_edgering(py: Python, number_cuts: u32, interpolation: &str, smoothness: f32, profile_shape_factor: f32, profile_shape: &str) }
        bind_python! { bpy.ops.mesh.symmetrize() => pub fn symmetrize(py: Python, direction: &str, threshold: f32) }
        bind_python! { bpy.ops.mesh.symmetry_snap() => pub fn symmetry_snap(py: Python, direction: &str, threshold: f32, factor: f32, use_center: bool) }
        bind_python! { bpy.ops.mesh.tris_convert_to_quads() => pub fn tris_convert_to_quads(py: Python, face_threshold: f32, shape_threshold: f32, uvs: bool, vcols: bool, seam: bool, sharp: bool, materials: bool) }
        bind_python! { bpy.ops.mesh.unsubdivide() => pub fn unsubdivide(py: Python, iterations: u32) }
        bind_python! { bpy.ops.mesh.uv_texture_add() => pub fn uv_texture_add(py: Python) }
        bind_python! { bpy.ops.mesh.uv_texture_remove() => pub fn uv_texture_remove(py: Python) }
        bind_python! { bpy.ops.mesh.uvs_reverse() => pub fn uvs_reverse(py: Python) }
        bind_python! { bpy.ops.mesh.uvs_rotate() => pub fn uvs_rotate(py: Python, use_ccw: bool) }
        bind_python! { bpy.ops.mesh.vert_connect() => pub fn vert_connect(py: Python) }
        bind_python! { bpy.ops.mesh.vert_connect_concave() => pub fn vert_connect_concave(py: Python) }
        bind_python! { bpy.ops.mesh.vert_connect_nonplanar() => pub fn vert_connect_nonplanar(py: Python, angle_limit: f32) }
        bind_python! { bpy.ops.mesh.vert_connect_path() => pub fn vert_connect_path(py: Python) }
        bind_python! { bpy.ops.mesh.vertices_smooth() => pub fn vertices_smooth(py: Python, factor: f32, repeat: u32, xaxis: bool, yaxis: bool, zaxis: bool, wait_for_input: bool) }
        bind_python! { bpy.ops.mesh.vertices_smooth_laplacian() => pub fn vertices_smooth_laplacian(py: Python, repeat: u32, lambda_factor: f32, lambda_border: f32, use_x: bool, use_y: bool, use_z: bool, preserve_volume: bool) }
        bind_python! { bpy.ops.mesh.wireframe() => pub fn wireframe(py: Python, use_boundary: bool, use_even_offset: bool, use_relative_offset: bool, use_replace: bool, thickness: f32, offset: f32, use_crease: bool, crease_weight: f32) }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.nla.html>
// pub mod nla {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.node.html>
pub mod node {
    use super::*;

    bind_python! {
        { with_gil::add_collection as pub add_collection(name: &str, session_uuid: i32) }
        { with_gil::add_file as pub add_file(filepath: &Path, name: &str, session_uuid: i32) }
        { with_gil::add_group as pub add_group(name: &str, session_uuid: i32) }
        { with_gil::add_group_asset as pub add_group_asset() }
        { with_gil::add_mask as pub add_mask(name: &str, session_uuid: i32) }
        { with_gil::add_object as pub add_object(name: &str, session_uuid: i32) }
        { with_gil::add_search as pub add_search(use_transform: bool) }
        { with_gil::attach as pub attach() }
        { with_gil::backimage_fit as pub backimage_fit() }
        { with_gil::backimage_move as pub backimage_move() }
        { with_gil::backimage_sample as pub backimage_sample() }
        { with_gil::backimage_zoom as pub backimage_zoom(factor: f32) }
        { with_gil::clear_viewer_border as pub clear_viewer_border() }
        { with_gil::clipboard_copy as pub clipboard_copy() }
        { with_gil::clipboard_paste as pub clipboard_paste(offset: [f32; 2]) }
        { with_gil::collapse_hide_unused_toggle as pub collapse_hide_unused_toggle() }
        { with_gil::cryptomatte_layer_add as pub cryptomatte_layer_add() }
        { with_gil::cryptomatte_layer_remove as pub cryptomatte_layer_remove() }
        { with_gil::deactivate_viewer as pub deactivate_viewer() }
        { with_gil::delete as pub delete() }
        { with_gil::delete_reconnect as pub delete_reconnect() }
        { with_gil::detach as pub detach() }
        { with_gil::duplicate as pub duplicate(keep_inputs: bool, linked: bool) }
        { with_gil::find_node as pub find_node() }
        { with_gil::gltf_settings_node_operator as pub gltf_settings_node_operator() }
        { with_gil::group_edit as pub group_edit(exit: bool) }
        { with_gil::group_insert as pub group_insert() }
        { with_gil::group_make as pub group_make() }
        { with_gil::group_separate as pub group_separate(r#type: &str) }
        { with_gil::group_ungroup as pub group_ungroup() }
        { with_gil::hide_socket_toggle as pub hide_socket_toggle() }
        { with_gil::hide_toggle as pub hide_toggle() }
        { with_gil::insert_offset as pub insert_offset() }
        { with_gil::join as pub join() }
        { with_gil::link as pub link(detach: bool, drag_start: [f32; 2], inside_padding: f32, outside_padding: f32, speed_ramp: f32, max_speed: f32, delay: f32, zoom_influence: f32) }
        { with_gil::link_make as pub link_make(replace: bool) }
        { with_gil::link_viewer as pub link_viewer() }
        { with_gil::links_detach as pub links_detach() }
        { with_gil::mute_toggle as pub mute_toggle() }
        { with_gil::new_geometry_node_group_assign as pub new_geometry_node_group_assign() }
        { with_gil::new_geometry_nodes_modifier as pub new_geometry_nodes_modifier() }
        { with_gil::new_node_tree as pub new_node_tree(r#type: &str, name: &str) }
        { with_gil::node_color_preset_add as pub node_color_preset_add(name: &str, remove_name: bool, remove_active: bool) }
        { with_gil::node_copy_color as pub node_copy_color() }
        { with_gil::options_toggle as pub options_toggle() }
        { with_gil::output_file_add_socket as pub output_file_add_socket(file_path: &str) }
        { with_gil::output_file_move_active_socket as pub output_file_move_active_socket(direction: &str) }
        { with_gil::output_file_remove_active_socket as pub output_file_remove_active_socket() }
        { with_gil::parent_set as pub parent_set() }
        { with_gil::preview_toggle as pub preview_toggle() }
        { with_gil::read_viewlayers as pub read_viewlayers() }
        { with_gil::render_changed as pub render_changed() }
        { with_gil::resize as pub resize() }
        { with_gil::select as pub select(extend: bool, deselect: bool, toggle: bool, deselect_all: bool, select_passthrough: bool, location: [u32; 2], socket_select: bool, clear_viewer: bool) }
        { with_gil::select_all as pub select_all(action: &str) }
        { with_gil::select_box as pub select_box(tweak: bool, xmin: i32, xmax: i32, ymin: i32, ymax: i32, wait_for_input: bool, mode: &str) }
        { with_gil::select_circle as pub select_circle(x: i32, y: i32, radius: u32, wait_for_input: bool, mode: &str) }
        { with_gil::select_grouped as pub select_grouped(extend: bool, r#type: &str) }
        { with_gil::select_linked_from as pub select_linked_from() }
        { with_gil::select_linked_to as pub select_linked_to() }
        { with_gil::select_same_type_step as pub select_same_type_step(prev: bool) }
        { with_gil::shader_script_update as pub shader_script_update() }
        { with_gil::simulation_zone_item_add as pub simulation_zone_item_add() }
        { with_gil::simulation_zone_item_move as pub simulation_zone_item_move(direction: &str) }
        { with_gil::simulation_zone_item_remove as pub simulation_zone_item_remove() }
        { with_gil::switch_view_update as pub switch_view_update() }
        { with_gil::tree_path_parent as pub tree_path_parent() }
        { with_gil::tree_socket_add as pub tree_socket_add(in_out: &str) }
        { with_gil::tree_socket_change_subtype as pub tree_socket_change_subtype(socket_subtype: &str) }
        { with_gil::tree_socket_change_type as pub tree_socket_change_type(in_out: &str, socket_type: &str) }
        { with_gil::tree_socket_move as pub tree_socket_move(direction: &str, in_out: &str) }
        { with_gil::tree_socket_remove as pub tree_socket_remove(in_out: &str) }
        { with_gil::view_all as pub view_all() }
        { with_gil::view_selected as pub view_selected() }
        { with_gil::viewer_border as pub viewer_border(xmin: i32, xmax: i32, ymin: i32, ymax: i32, wait_for_input: bool) }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.node.add_collection() => pub fn add_collection(py: Python, name: &str, session_uuid: i32) }
        bind_python! { bpy.ops.node.add_file() => pub fn add_file(py: Python, filepath: &Path, name: &str, session_uuid: i32) }
        bind_python! { bpy.ops.node.add_group() => pub fn add_group(py: Python, name: &str, session_uuid: i32) }
        bind_python! { bpy.ops.node.add_group_asset() => pub fn add_group_asset(py: Python) }
        bind_python! { bpy.ops.node.add_mask() => pub fn add_mask(py: Python, name: &str, session_uuid: i32) }
        bind_python! { bpy.ops.node.add_object() => pub fn add_object(py: Python, name: &str, session_uuid: i32) }
        bind_python! { bpy.ops.node.add_search() => pub fn add_search(py: Python, use_transform: bool) }
        bind_python! { bpy.ops.node.attach() => pub fn attach(py: Python) }
        bind_python! { bpy.ops.node.backimage_fit() => pub fn backimage_fit(py: Python) }
        bind_python! { bpy.ops.node.backimage_move() => pub fn backimage_move(py: Python) }
        bind_python! { bpy.ops.node.backimage_sample() => pub fn backimage_sample(py: Python) }
        bind_python! { bpy.ops.node.backimage_zoom() => pub fn backimage_zoom(py: Python, factor: f32) }
        bind_python! { bpy.ops.node.clear_viewer_border() => pub fn clear_viewer_border(py: Python) }
        bind_python! { bpy.ops.node.clipboard_copy() => pub fn clipboard_copy(py: Python) }
        bind_python! { bpy.ops.node.clipboard_paste() => pub fn clipboard_paste(py: Python, offset: [f32; 2]) }
        bind_python! { bpy.ops.node.collapse_hide_unused_toggle() => pub fn collapse_hide_unused_toggle(py: Python) }
        bind_python! { bpy.ops.node.cryptomatte_layer_add() => pub fn cryptomatte_layer_add(py: Python) }
        bind_python! { bpy.ops.node.cryptomatte_layer_remove() => pub fn cryptomatte_layer_remove(py: Python) }
        bind_python! { bpy.ops.node.deactivate_viewer() => pub fn deactivate_viewer(py: Python) }
        bind_python! { bpy.ops.node.delete() => pub fn delete(py: Python) }
        bind_python! { bpy.ops.node.delete_reconnect() => pub fn delete_reconnect(py: Python) }
        bind_python! { bpy.ops.node.detach() => pub fn detach(py: Python) }
        bind_python! { bpy.ops.node.duplicate() => pub fn duplicate(py: Python, keep_inputs: bool, linked: bool) }
        bind_python! { bpy.ops.node.find_node() => pub fn find_node(py: Python) }
        bind_python! { bpy.ops.node.gltf_settings_node_operator() => pub fn gltf_settings_node_operator(py: Python) }
        bind_python! { bpy.ops.node.group_edit() => pub fn group_edit(py: Python, exit: bool) }
        bind_python! { bpy.ops.node.group_insert() => pub fn group_insert(py: Python) }
        bind_python! { bpy.ops.node.group_make() => pub fn group_make(py: Python) }
        bind_python! { bpy.ops.node.group_separate() => pub fn group_separate(py: Python, r#type: &str) }
        bind_python! { bpy.ops.node.group_ungroup() => pub fn group_ungroup(py: Python) }
        bind_python! { bpy.ops.node.hide_socket_toggle() => pub fn hide_socket_toggle(py: Python) }
        bind_python! { bpy.ops.node.hide_toggle() => pub fn hide_toggle(py: Python) }
        bind_python! { bpy.ops.node.insert_offset() => pub fn insert_offset(py: Python) }
        bind_python! { bpy.ops.node.join() => pub fn join(py: Python) }
        bind_python! { bpy.ops.node.link() => pub fn link(py: Python, detach: bool, drag_start: [f32; 2], inside_padding: f32, outside_padding: f32, speed_ramp: f32, max_speed: f32, delay: f32, zoom_influence: f32) }
        bind_python! { bpy.ops.node.link_make() => pub fn link_make(py: Python, replace: bool) }
        bind_python! { bpy.ops.node.link_viewer() => pub fn link_viewer(py: Python) }
        bind_python! { bpy.ops.node.links_detach() => pub fn links_detach(py: Python) }
        bind_python! { bpy.ops.node.mute_toggle() => pub fn mute_toggle(py: Python) }
        bind_python! { bpy.ops.node.new_geometry_node_group_assign() => pub fn new_geometry_node_group_assign(py: Python) }
        bind_python! { bpy.ops.node.new_geometry_nodes_modifier() => pub fn new_geometry_nodes_modifier(py: Python) }
        bind_python! { bpy.ops.node.new_node_tree() => pub fn new_node_tree(py: Python, r#type: &str, name: &str) }
        bind_python! { bpy.ops.node.node_color_preset_add() => pub fn node_color_preset_add(py: Python, name: &str, remove_name: bool, remove_active: bool) }
        bind_python! { bpy.ops.node.node_copy_color() => pub fn node_copy_color(py: Python) }
        bind_python! { bpy.ops.node.options_toggle() => pub fn options_toggle(py: Python) }
        bind_python! { bpy.ops.node.output_file_add_socket() => pub fn output_file_add_socket(py: Python, file_path: &str) }
        bind_python! { bpy.ops.node.output_file_move_active_socket() => pub fn output_file_move_active_socket(py: Python, direction: &str) }
        bind_python! { bpy.ops.node.output_file_remove_active_socket() => pub fn output_file_remove_active_socket(py: Python) }
        bind_python! { bpy.ops.node.parent_set() => pub fn parent_set(py: Python) }
        bind_python! { bpy.ops.node.preview_toggle() => pub fn preview_toggle(py: Python) }
        bind_python! { bpy.ops.node.read_viewlayers() => pub fn read_viewlayers(py: Python) }
        bind_python! { bpy.ops.node.render_changed() => pub fn render_changed(py: Python) }
        bind_python! { bpy.ops.node.resize() => pub fn resize(py: Python) }
        bind_python! { bpy.ops.node.select() => pub fn select(py: Python, extend: bool, deselect: bool, toggle: bool, deselect_all: bool, select_passthrough: bool, location: [u32; 2], socket_select: bool, clear_viewer: bool) }
        bind_python! { bpy.ops.node.select_all() => pub fn select_all(py: Python, action: &str) }
        bind_python! { bpy.ops.node.select_box() => pub fn select_box(py: Python, tweak: bool, xmin: i32, xmax: i32, ymin: i32, ymax: i32, wait_for_input: bool, mode: &str) }
        bind_python! { bpy.ops.node.select_circle() => pub fn select_circle(py: Python, x: i32, y: i32, radius: u32, wait_for_input: bool, mode: &str) }
        bind_python! { bpy.ops.node.select_grouped() => pub fn select_grouped(py: Python, extend: bool, r#type: &str) }
        bind_python! { bpy.ops.node.select_linked_from() => pub fn select_linked_from(py: Python) }
        bind_python! { bpy.ops.node.select_linked_to() => pub fn select_linked_to(py: Python) }
        bind_python! { bpy.ops.node.select_same_type_step() => pub fn select_same_type_step(py: Python, prev: bool) }
        bind_python! { bpy.ops.node.shader_script_update() => pub fn shader_script_update(py: Python) }
        bind_python! { bpy.ops.node.simulation_zone_item_add() => pub fn simulation_zone_item_add(py: Python) }
        bind_python! { bpy.ops.node.simulation_zone_item_move() => pub fn simulation_zone_item_move(py: Python, direction: &str) }
        bind_python! { bpy.ops.node.simulation_zone_item_remove() => pub fn simulation_zone_item_remove(py: Python) }
        bind_python! { bpy.ops.node.switch_view_update() => pub fn switch_view_update(py: Python) }
        bind_python! { bpy.ops.node.tree_path_parent() => pub fn tree_path_parent(py: Python) }
        bind_python! { bpy.ops.node.tree_socket_add() => pub fn tree_socket_add(py: Python, in_out: &str) }
        bind_python! { bpy.ops.node.tree_socket_change_subtype() => pub fn tree_socket_change_subtype(py: Python, socket_subtype: &str) }
        bind_python! { bpy.ops.node.tree_socket_change_type() => pub fn tree_socket_change_type(py: Python, in_out: &str, socket_type: &str) }
        bind_python! { bpy.ops.node.tree_socket_move() => pub fn tree_socket_move(py: Python, direction: &str, in_out: &str) }
        bind_python! { bpy.ops.node.tree_socket_remove() => pub fn tree_socket_remove(py: Python, in_out: &str) }
        bind_python! { bpy.ops.node.view_all() => pub fn view_all(py: Python) }
        bind_python! { bpy.ops.node.view_selected() => pub fn view_selected(py: Python) }
        bind_python! { bpy.ops.node.viewer_border() => pub fn viewer_border(py: Python, xmin: i32, xmax: i32, ymin: i32, ymax: i32, wait_for_input: bool) }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.object.html>
pub mod object {
    use super::*;

    bind_python! {
        { with_gil::add as pub add(radius: f32, r#type: ObjectType, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::add_named as pub add_named(linked: bool, name: &str, session_uuid: i32, matrix: ([f32; 4], [f32; 4], [f32; 4], [f32; 4]), drop_x: i32, drop_y: i32) }
        { with_gil::anim_transforms_to_deltas as pub anim_transforms_to_deltas() }
        { with_gil::armature_add as pub armature_add(radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::assign_property_defaults as pub assign_property_defaults(process_data: bool, process_bones: bool) }
        { with_gil::bake_image as pub bake_image() }
        { with_gil::camera_add as pub camera_add(enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::clear_override_library as pub clear_override_library() }
        { with_gil::collection_add as pub collection_add() }
        { with_gil::collection_external_asset_drop as pub collection_external_asset_drop(session_uuid: i32, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3], use_instance: bool, drop_x: i32, drop_y: i32, collection: &str) }
        { with_gil::collection_instance_add as pub collection_instance_add(name: &str, collection: &str, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3], session_uuid: i32, drop_x: i32, drop_y: i32) }
        { with_gil::collection_link as pub collection_link(collection: &str) }
        { with_gil::collection_objects_select as pub collection_objects_select() }
        { with_gil::collection_remove as pub collection_remove() }
        { with_gil::collection_unlink as pub collection_unlink() }
        { with_gil::constraint_add as pub constraint_add(r#type: &str) }
        { with_gil::constraint_add_with_targets as pub constraint_add_with_targets(r#type: &str) }
        { with_gil::constraints_clear as pub constraints_clear() }
        { with_gil::constraints_copy as pub constraints_copy() }
        { with_gil::convert as pub convert(target: &str, keep_original: bool, merge_customdata: bool, angle: f32, thickness: u32, seams: bool, faces: bool, offset: f32) }
        { with_gil::correctivesmooth_bind as pub correctivesmooth_bind(modifier: &str) }
        { with_gil::curves_empty_hair_add as pub curves_empty_hair_add(align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::curves_random_add as pub curves_random_add(align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::data_instance_add as pub data_instance_add(name: &str, session_uuid: i32, r#type: &str, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3], drop_x: i32, drop_y: i32) }
        { with_gil::data_transfer as pub data_transfer(use_reverse_transfer: bool, use_freeze: bool, data_type: &str, use_create: bool, vert_mapping: &str, edge_mapping: &str, loop_mapping: &str, poly_mapping: &str, use_auto_transform: bool, use_object_transform: bool, use_max_distance: bool, max_distance: f32, ray_radius: f32, islands_precision: f32, layers_select_src: &str, layers_select_dst: &str, mix_mode: &str, mix_factor: f32) }
        { with_gil::datalayout_transfer as pub datalayout_transfer(modifier: &str, data_type: &str, use_delete: bool, layers_select_src: &str, layers_select_dst: &str) }
        { with_gil::delete as pub delete(use_global: bool, confirm: bool) }
        { with_gil::drop_geometry_nodes as pub drop_geometry_nodes(session_uuid: i32) }
        { with_gil::drop_named_image as pub drop_named_image(filepath: &Path, relative_path: bool, name: &str, session_uuid: i32, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::drop_named_material as pub drop_named_material(name: &str, session_uuid: i32) }
        { with_gil::duplicate as pub duplicate(linked: bool, mode: &str) }
        { with_gil::duplicates_make_real as pub duplicates_make_real(use_base_parent: bool, use_hierarchy: bool) }
        { with_gil::editmode_toggle as pub editmode_toggle() }
        { with_gil::effector_add as pub effector_add(r#type: &str, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::empty_add as pub empty_add(r#type: &str, radius: f32, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::explode_refresh as pub explode_refresh(modifier: &str) }
        { with_gil::face_map_add as pub face_map_add() }
        { with_gil::face_map_assign as pub face_map_assign() }
        { with_gil::face_map_deselect as pub face_map_deselect() }
        { with_gil::face_map_move as pub face_map_move(direction: &str) }
        { with_gil::face_map_remove as pub face_map_remove() }
        { with_gil::face_map_remove_from as pub face_map_remove_from() }
        { with_gil::face_map_select as pub face_map_select() }
        { with_gil::forcefield_toggle as pub forcefield_toggle() }
        { with_gil::geometry_node_tree_copy_assign as pub geometry_node_tree_copy_assign() }
        { with_gil::geometry_nodes_input_attribute_toggle as pub geometry_nodes_input_attribute_toggle(prop_path: &str, modifier_name: &str) }
        { with_gil::geometry_nodes_move_to_nodes as pub geometry_nodes_move_to_nodes() }
        { with_gil::gpencil_add as pub gpencil_add(radius: f32, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3], r#type: &str, use_in_front: bool, stroke_depth_offset: f32, use_lights: bool, stroke_depth_order: &str) }
        { with_gil::gpencil_modifier_add as pub gpencil_modifier_add(r#type: &str) }
        { with_gil::gpencil_modifier_apply as pub gpencil_modifier_apply(apply_as: &str, modifier: &str, report: bool) }
        { with_gil::gpencil_modifier_copy as pub gpencil_modifier_copy(modifier: &str) }
        { with_gil::gpencil_modifier_copy_to_selected as pub gpencil_modifier_copy_to_selected(modifier: &str) }
        { with_gil::gpencil_modifier_move_down as pub gpencil_modifier_move_down(modifier: &str) }
        { with_gil::gpencil_modifier_move_to_index as pub gpencil_modifier_move_to_index(modifier: &str, index: i32) }
        { with_gil::gpencil_modifier_move_up as pub gpencil_modifier_move_up(modifier: &str) }
        { with_gil::gpencil_modifier_remove as pub gpencil_modifier_remove(modifier: &str, report: bool) }
        { with_gil::hide_collection as pub hide_collection(collection_index: i32, toggle: bool, extend: bool) }
        { with_gil::hide_render_clear_all as pub hide_render_clear_all() }
        { with_gil::hide_view_clear as pub hide_view_clear(select: bool) }
        { with_gil::hide_view_set as pub hide_view_set(unselected: bool) }
        { with_gil::hook_add_newob as pub hook_add_newob() }
        { with_gil::hook_add_selob as pub hook_add_selob(use_bone: bool) }
        { with_gil::hook_assign as pub hook_assign(modifier: &str) }
        { with_gil::hook_recenter as pub hook_recenter(modifier: &str) }
        { with_gil::hook_remove as pub hook_remove(modifier: &str) }
        { with_gil::hook_reset as pub hook_reset(modifier: &str) }
        { with_gil::hook_select as pub hook_select(modifier: &str) }
        { with_gil::instance_offset_from_cursor as pub instance_offset_from_cursor() }
        { with_gil::instance_offset_from_object as pub instance_offset_from_object() }
        { with_gil::instance_offset_to_cursor as pub instance_offset_to_cursor() }
        { with_gil::isolate_type_render as pub isolate_type_render() }
        { with_gil::join as pub join() }
        { with_gil::join_shapes as pub join_shapes() }
        { with_gil::join_uvs as pub join_uvs() }
        { with_gil::laplaciandeform_bind as pub laplaciandeform_bind(modifier: &str) }
        { with_gil::light_add as pub light_add(r#type: LightType, radius: f32, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::lightprobe_add as pub lightprobe_add(r#type: &str, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::lightprobe_cache_bake as pub lightprobe_cache_bake(delay: i32, subset: &str) }
        { with_gil::lightprobe_cache_free as pub lightprobe_cache_free() }
        { with_gil::lineart_bake_strokes as pub lineart_bake_strokes() }
        { with_gil::lineart_bake_strokes_all as pub lineart_bake_strokes_all() }
        { with_gil::lineart_clear as pub lineart_clear() }
        { with_gil::lineart_clear_all as pub lineart_clear_all() }
        { with_gil::link_to_collection as pub link_to_collection(collection_index: i32, is_new: bool, new_collection_name: &str) }
        { with_gil::load_background_image as pub load_background_image(filepath: &Path) }
        { with_gil::load_reference_image as pub load_reference_image(filepath: &Path) }
        { with_gil::location_clear as pub location_clear(clear_delta: bool) }
        { with_gil::make_dupli_face as pub make_dupli_face() }
        { with_gil::make_links_data as pub make_links_data(r#type: &str) }
        { with_gil::make_links_scene as pub make_links_scene(scene: &str) }
        { with_gil::make_local as pub make_local(r#type: &str) }
        { with_gil::make_override_library as pub make_override_library(collection: i32) }
        { with_gil::make_single_user as pub make_single_user(r#type: &str, object: bool, obdata: bool, material: bool, animation: bool, obdata_animation: bool) }
        { with_gil::material_slot_add as pub material_slot_add() }
        { with_gil::material_slot_assign as pub material_slot_assign() }
        { with_gil::material_slot_copy as pub material_slot_copy() }
        { with_gil::material_slot_deselect as pub material_slot_deselect() }
        { with_gil::material_slot_move as pub material_slot_move(direction: &str) }
        { with_gil::material_slot_remove as pub material_slot_remove() }
        { with_gil::material_slot_remove_unused as pub material_slot_remove_unused() }
        { with_gil::material_slot_select as pub material_slot_select() }
        { with_gil::meshdeform_bind as pub meshdeform_bind(modifier: &str) }
        { with_gil::metaball_add as pub metaball_add(r#type: &str, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::mode_set as pub mode_set(mode: ObjectMode, toggle: bool) }
        { with_gil::modifier_add as pub modifier_add(r#type: ModifierType) }
        { with_gil::modifier_apply as pub modifier_apply(modifier: &str, report: bool, merge_customdata: bool, single_user: bool) }
        { with_gil::modifier_apply_as_shapekey as pub modifier_apply_as_shapekey(keep_modifier: bool, modifier: &str, report: bool) }
        { with_gil::modifier_convert as pub modifier_convert(modifier: &str) }
        { with_gil::modifier_copy as pub modifier_copy(modifier: &str) }
        { with_gil::modifier_copy_to_selected as pub modifier_copy_to_selected(modifier: &str) }
        { with_gil::modifier_move_down as pub modifier_move_down(modifier: &str) }
        { with_gil::modifier_move_to_index as pub modifier_move_to_index(modifier: &str, index: i32) }
        { with_gil::modifier_move_up as pub modifier_move_up(modifier: &str) }
        { with_gil::modifier_remove as pub modifier_remove(modifier: &str, report: bool) }
        { with_gil::modifier_set_active as pub modifier_set_active(modifier: &str) }
        { with_gil::move_to_collection as pub move_to_collection(collection_index: i32, is_new: bool, new_collection_name: &str) }
        { with_gil::multires_base_apply as pub multires_base_apply(modifier: &str) }
        { with_gil::multires_external_pack as pub multires_external_pack() }
        { with_gil::multires_external_save as pub multires_external_save(filepath: &Path) }
        { with_gil::multires_higher_levels_delete as pub multires_higher_levels_delete(modifier: &str) }
        { with_gil::multires_rebuild_subdiv as pub multires_rebuild_subdiv(modifier: &str) }
        { with_gil::multires_reshape as pub multires_reshape(modifier: &str) }
        { with_gil::multires_subdivide as pub multires_subdivide(modifier: &str, mode: &str) }
        { with_gil::multires_unsubdivide as pub multires_unsubdivide(modifier: &str) }
        { with_gil::ocean_bake as pub ocean_bake(modifier: &str, free: bool) }
        { with_gil::origin_clear as pub origin_clear() }
        { with_gil::origin_set as pub origin_set(r#type: OriginType, center: OriginCenter) }
        { with_gil::parent_clear as pub parent_clear(r#type: &str) }
        { with_gil::parent_inverse_apply as pub parent_inverse_apply() }
        { with_gil::parent_no_inverse_set as pub parent_no_inverse_set(confirm: bool, keep_transform: bool) }
        { with_gil::parent_set as pub parent_set(r#type: &str, xmirror: bool, keep_transform: bool) }
        { with_gil::particle_system_add as pub particle_system_add() }
        { with_gil::particle_system_remove as pub particle_system_remove() }
        { with_gil::paths_calculate as pub paths_calculate(display_type: &str, range: &str) }
        { with_gil::paths_clear as pub paths_clear(only_selected: bool) }
        { with_gil::paths_update as pub paths_update() }
        { with_gil::paths_update_visible as pub paths_update_visible() }
        { with_gil::pointcloud_add as pub pointcloud_add(align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::posemode_toggle as pub posemode_toggle() }
        { with_gil::quadriflow_remesh as pub quadriflow_remesh(use_mesh_symmetry: bool, use_preserve_sharp: bool, use_preserve_boundary: bool, preserve_paint_mask: bool, smooth_normals: bool, mode: &str, target_ratio: f32, target_edge_length: f32, target_faces: u32, mesh_area: f32, seed: u32) }
        { with_gil::quick_explode as pub quick_explode(style: &str, amount: u32, frame_duration: u32, frame_start: u32, frame_end: u32, velocity: f32, fade: bool) }
        { with_gil::quick_fur as pub quick_fur(density: &str, length: f32, radius: f32, view_percentage: f32, apply_hair_guides: bool, use_noise: bool, use_frizz: bool) }
        { with_gil::quick_liquid as pub quick_liquid(show_flows: bool) }
        { with_gil::quick_smoke as pub quick_smoke(style: &str, show_flows: bool) }
        { with_gil::randomize_transform as pub randomize_transform(random_seed: u32, use_delta: bool, use_loc: bool, loc: [f32; 3], use_rot: bool, rot: [f32; 3], use_scale: bool, scale_even: bool, scale: [f32; 3]) }
        { with_gil::reset_override_library as pub reset_override_library() }
        { with_gil::rotation_clear as pub rotation_clear(clear_delta: bool) }
        { with_gil::scale_clear as pub scale_clear(clear_delta: bool) }
        { with_gil::select_all as pub select_all(action: &str) }
        { with_gil::select_by_type as pub select_by_type(extend: bool, r#type: &str) }
        { with_gil::select_camera as pub select_camera(extend: bool) }
        { with_gil::select_grouped as pub select_grouped(extend: bool, r#type: &str) }
        { with_gil::select_hierarchy as pub select_hierarchy(direction: &str, extend: bool) }
        { with_gil::select_less as pub select_less() }
        { with_gil::select_linked as pub select_linked(extend: bool, r#type: &str) }
        { with_gil::select_mirror as pub select_mirror(extend: bool) }
        { with_gil::select_more as pub select_more() }
        { with_gil::select_pattern as pub select_pattern(pattern: &str, case_sensitive: bool, extend: bool) }
        { with_gil::select_random as pub select_random(ratio: f32, seed: u32, action: &str) }
        { with_gil::select_same_collection as pub select_same_collection(collection: &str) }
        { with_gil::shade_flat as pub shade_flat() }
        { with_gil::shade_smooth as pub shade_smooth(use_auto_smooth: bool, auto_smooth_angle: f32) }
        { with_gil::shaderfx_add as pub shaderfx_add(r#type: &str) }
        { with_gil::shaderfx_copy as pub shaderfx_copy(shaderfx: &str) }
        { with_gil::shaderfx_move_down as pub shaderfx_move_down(shaderfx: &str) }
        { with_gil::shaderfx_move_to_index as pub shaderfx_move_to_index(shaderfx: &str, index: i32) }
        { with_gil::shaderfx_move_up as pub shaderfx_move_up(shaderfx: &str) }
        { with_gil::shaderfx_remove as pub shaderfx_remove(shaderfx: &str, report: bool) }
        { with_gil::shape_key_add as pub shape_key_add(from_mix: bool) }
        { with_gil::shape_key_clear as pub shape_key_clear() }
        { with_gil::shape_key_mirror as pub shape_key_mirror(use_topology: bool) }
        { with_gil::shape_key_move as pub shape_key_move(r#type: &str) }
        { with_gil::shape_key_remove as pub shape_key_remove(all: bool, apply_mix: bool) }
        { with_gil::shape_key_retime as pub shape_key_retime() }
        { with_gil::shape_key_transfer as pub shape_key_transfer(mode: &str, use_clamp: bool) }
        { with_gil::simulation_nodes_cache_bake as pub simulation_nodes_cache_bake(selected: bool) }
        { with_gil::simulation_nodes_cache_calculate_to_frame as pub simulation_nodes_cache_calculate_to_frame(selected: bool) }
        { with_gil::simulation_nodes_cache_delete as pub simulation_nodes_cache_delete(selected: bool) }
        { with_gil::skin_armature_create as pub skin_armature_create(modifier: &str) }
        { with_gil::skin_loose_mark_clear as pub skin_loose_mark_clear(action: &str) }
        { with_gil::skin_radii_equalize as pub skin_radii_equalize() }
        { with_gil::skin_root_mark as pub skin_root_mark() }
        { with_gil::speaker_add as pub speaker_add(enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::subdivision_set as pub subdivision_set(level: u32, relative: bool) }
        { with_gil::surfacedeform_bind as pub surfacedeform_bind(modifier: &str) }
        { with_gil::text_add as pub text_add(radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::track_clear as pub track_clear(r#type: &str) }
        { with_gil::track_set as pub track_set(r#type: &str) }
        { with_gil::transfer_mode as pub transfer_mode(use_flash_on_transfer: bool) }
        { with_gil::transform_apply as pub transform_apply(location: bool, rotation: bool, scale: bool, properties: bool, isolate_users: bool) }
        { with_gil::transform_axis_target as pub transform_axis_target() }
        { with_gil::transform_to_mouse as pub transform_to_mouse(name: &str, session_uuid: i32, matrix: ([f32; 4], [f32; 4], [f32; 4], [f32; 4]), drop_x: i32, drop_y: i32) }
        { with_gil::transforms_to_deltas as pub transforms_to_deltas(mode: &str, reset_values: bool) }
        { with_gil::unlink_data as pub unlink_data() }
        { with_gil::vertex_group_add as pub vertex_group_add() }
        { with_gil::vertex_group_assign as pub vertex_group_assign() }
        { with_gil::vertex_group_assign_new as pub vertex_group_assign_new() }
        { with_gil::vertex_group_clean as pub vertex_group_clean(group_select_mode: &str, limit: f32, keep_single: bool) }
        { with_gil::vertex_group_copy as pub vertex_group_copy() }
        { with_gil::vertex_group_copy_to_selected as pub vertex_group_copy_to_selected() }
        { with_gil::vertex_group_deselect as pub vertex_group_deselect() }
        { with_gil::vertex_group_invert as pub vertex_group_invert(group_select_mode: &str, auto_assign: bool, auto_remove: bool) }
        { with_gil::vertex_group_levels as pub vertex_group_levels(group_select_mode: &str, offset: f32, gain: f32) }
        { with_gil::vertex_group_limit_total as pub vertex_group_limit_total(group_select_mode: &str, limit: u32) }
        { with_gil::vertex_group_lock as pub vertex_group_lock(action: &str, mask: &str) }
        { with_gil::vertex_group_mirror as pub vertex_group_mirror(mirror_weights: bool, flip_group_names: bool, all_groups: bool, use_topology: bool) }
        { with_gil::vertex_group_move as pub vertex_group_move(direction: &str) }
        { with_gil::vertex_group_normalize as pub vertex_group_normalize() }
        { with_gil::vertex_group_normalize_all as pub vertex_group_normalize_all(group_select_mode: &str, lock_active: bool) }
        { with_gil::vertex_group_quantize as pub vertex_group_quantize(group_select_mode: &str, steps: u32) }
        { with_gil::vertex_group_remove as pub vertex_group_remove(all: bool, all_unlocked: bool) }
        { with_gil::vertex_group_remove_from as pub vertex_group_remove_from(use_all_groups: bool, use_all_verts: bool) }
        { with_gil::vertex_group_select as pub vertex_group_select() }
        { with_gil::vertex_group_set_active as pub vertex_group_set_active(group: &str) }
        { with_gil::vertex_group_smooth as pub vertex_group_smooth(group_select_mode: &str, factor: f32, repeat: u32, expand: f32) }
        { with_gil::vertex_group_sort as pub vertex_group_sort(sort_type: &str) }
        { with_gil::vertex_parent_set as pub vertex_parent_set(confirm: bool) }
        { with_gil::vertex_weight_copy as pub vertex_weight_copy() }
        { with_gil::vertex_weight_delete as pub vertex_weight_delete(weight_group: i32) }
        { with_gil::vertex_weight_normalize_active_vertex as pub vertex_weight_normalize_active_vertex() }
        { with_gil::vertex_weight_paste as pub vertex_weight_paste(weight_group: i32) }
        { with_gil::vertex_weight_set_active as pub vertex_weight_set_active(weight_group: i32) }
        { with_gil::visual_transform_apply as pub visual_transform_apply() }
        { with_gil::volume_add as pub volume_add(align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        { with_gil::voxel_remesh as pub voxel_remesh() }
        { with_gil::voxel_size_edit as pub voxel_size_edit() }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.object.add() => pub fn add(py: Python, radius: f32, r#type: ObjectType, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.add_named() => pub fn add_named(py: Python, linked: bool, name: &str, session_uuid: i32, matrix: ([f32; 4], [f32; 4], [f32; 4], [f32; 4]), drop_x: i32, drop_y: i32) }
        bind_python! { bpy.ops.object.anim_transforms_to_deltas() => pub fn anim_transforms_to_deltas(py: Python) }
        bind_python! { bpy.ops.object.armature_add() => pub fn armature_add(py: Python, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.assign_property_defaults() => pub fn assign_property_defaults(py: Python, process_data: bool, process_bones: bool) }
        bind_python! { bpy.ops.object.bake_image() => pub fn bake_image(py: Python) }
        bind_python! { bpy.ops.object.camera_add() => pub fn camera_add(py: Python, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.clear_override_library() => pub fn clear_override_library(py: Python) }
        bind_python! { bpy.ops.object.collection_add() => pub fn collection_add(py: Python) }
        bind_python! { bpy.ops.object.collection_external_asset_drop() => pub fn collection_external_asset_drop(py: Python, session_uuid: i32, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3], use_instance: bool, drop_x: i32, drop_y: i32, collection: &str) }
        bind_python! { bpy.ops.object.collection_instance_add() => pub fn collection_instance_add(py: Python, name: &str, collection: &str, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3], session_uuid: i32, drop_x: i32, drop_y: i32) }
        bind_python! { bpy.ops.object.collection_link() => pub fn collection_link(py: Python, collection: &str) }
        bind_python! { bpy.ops.object.collection_objects_select() => pub fn collection_objects_select(py: Python) }
        bind_python! { bpy.ops.object.collection_remove() => pub fn collection_remove(py: Python) }
        bind_python! { bpy.ops.object.collection_unlink() => pub fn collection_unlink(py: Python) }
        bind_python! { bpy.ops.object.constraint_add() => pub fn constraint_add(py: Python, r#type: &str) }
        bind_python! { bpy.ops.object.constraint_add_with_targets() => pub fn constraint_add_with_targets(py: Python, r#type: &str) }
        bind_python! { bpy.ops.object.constraints_clear() => pub fn constraints_clear(py: Python) }
        bind_python! { bpy.ops.object.constraints_copy() => pub fn constraints_copy(py: Python) }
        bind_python! { bpy.ops.object.convert() => pub fn convert(py: Python, target: &str, keep_original: bool, merge_customdata: bool, angle: f32, thickness: u32, seams: bool, faces: bool, offset: f32) }
        bind_python! { bpy.ops.object.correctivesmooth_bind() => pub fn correctivesmooth_bind(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.curves_empty_hair_add() => pub fn curves_empty_hair_add(py: Python, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.curves_random_add() => pub fn curves_random_add(py: Python, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.data_instance_add() => pub fn data_instance_add(py: Python, name: &str, session_uuid: i32, r#type: &str, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3], drop_x: i32, drop_y: i32) }
        bind_python! { bpy.ops.object.data_transfer() => pub fn data_transfer(py: Python, use_reverse_transfer: bool, use_freeze: bool, data_type: &str, use_create: bool, vert_mapping: &str, edge_mapping: &str, loop_mapping: &str, poly_mapping: &str, use_auto_transform: bool, use_object_transform: bool, use_max_distance: bool, max_distance: f32, ray_radius: f32, islands_precision: f32, layers_select_src: &str, layers_select_dst: &str, mix_mode: &str, mix_factor: f32) }
        bind_python! { bpy.ops.object.datalayout_transfer() => pub fn datalayout_transfer(py: Python, modifier: &str, data_type: &str, use_delete: bool, layers_select_src: &str, layers_select_dst: &str) }
        bind_python! { bpy.ops.object.delete() => pub fn delete(py: Python, use_global: bool, confirm: bool) }
        bind_python! { bpy.ops.object.drop_geometry_nodes() => pub fn drop_geometry_nodes(py: Python, session_uuid: i32) }
        bind_python! { bpy.ops.object.drop_named_image() => pub fn drop_named_image(py: Python, filepath: &Path, relative_path: bool, name: &str, session_uuid: i32, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.drop_named_material() => pub fn drop_named_material(py: Python, name: &str, session_uuid: i32) }
        bind_python! { bpy.ops.object.duplicate() => pub fn duplicate(py: Python, linked: bool, mode: &str) }
        bind_python! { bpy.ops.object.duplicates_make_real() => pub fn duplicates_make_real(py: Python, use_base_parent: bool, use_hierarchy: bool) }
        bind_python! { bpy.ops.object.editmode_toggle() => pub fn editmode_toggle(py: Python) }
        bind_python! { bpy.ops.object.effector_add() => pub fn effector_add(py: Python, r#type: &str, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.empty_add() => pub fn empty_add(py: Python, r#type: &str, radius: f32, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.explode_refresh() => pub fn explode_refresh(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.face_map_add() => pub fn face_map_add(py: Python) }
        bind_python! { bpy.ops.object.face_map_assign() => pub fn face_map_assign(py: Python) }
        bind_python! { bpy.ops.object.face_map_deselect() => pub fn face_map_deselect(py: Python) }
        bind_python! { bpy.ops.object.face_map_move() => pub fn face_map_move(py: Python, direction: &str) }
        bind_python! { bpy.ops.object.face_map_remove() => pub fn face_map_remove(py: Python) }
        bind_python! { bpy.ops.object.face_map_remove_from() => pub fn face_map_remove_from(py: Python) }
        bind_python! { bpy.ops.object.face_map_select() => pub fn face_map_select(py: Python) }
        bind_python! { bpy.ops.object.forcefield_toggle() => pub fn forcefield_toggle(py: Python) }
        bind_python! { bpy.ops.object.geometry_node_tree_copy_assign() => pub fn geometry_node_tree_copy_assign(py: Python) }
        bind_python! { bpy.ops.object.geometry_nodes_input_attribute_toggle() => pub fn geometry_nodes_input_attribute_toggle(py: Python, prop_path: &str, modifier_name: &str) }
        bind_python! { bpy.ops.object.geometry_nodes_move_to_nodes() => pub fn geometry_nodes_move_to_nodes(py: Python) }
        bind_python! { bpy.ops.object.gpencil_add() => pub fn gpencil_add(py: Python, radius: f32, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3], r#type: &str, use_in_front: bool, stroke_depth_offset: f32, use_lights: bool, stroke_depth_order: &str) }
        bind_python! { bpy.ops.object.gpencil_modifier_add() => pub fn gpencil_modifier_add(py: Python, r#type: &str) }
        bind_python! { bpy.ops.object.gpencil_modifier_apply() => pub fn gpencil_modifier_apply(py: Python, apply_as: &str, modifier: &str, report: bool) }
        bind_python! { bpy.ops.object.gpencil_modifier_copy() => pub fn gpencil_modifier_copy(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.gpencil_modifier_copy_to_selected() => pub fn gpencil_modifier_copy_to_selected(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.gpencil_modifier_move_down() => pub fn gpencil_modifier_move_down(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.gpencil_modifier_move_to_index() => pub fn gpencil_modifier_move_to_index(py: Python, modifier: &str, index: i32) }
        bind_python! { bpy.ops.object.gpencil_modifier_move_up() => pub fn gpencil_modifier_move_up(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.gpencil_modifier_remove() => pub fn gpencil_modifier_remove(py: Python, modifier: &str, report: bool) }
        bind_python! { bpy.ops.object.hide_collection() => pub fn hide_collection(py: Python, collection_index: i32, toggle: bool, extend: bool) }
        bind_python! { bpy.ops.object.hide_render_clear_all() => pub fn hide_render_clear_all(py: Python) }
        bind_python! { bpy.ops.object.hide_view_clear() => pub fn hide_view_clear(py: Python, select: bool) }
        bind_python! { bpy.ops.object.hide_view_set() => pub fn hide_view_set(py: Python, unselected: bool) }
        bind_python! { bpy.ops.object.hook_add_newob() => pub fn hook_add_newob(py: Python) }
        bind_python! { bpy.ops.object.hook_add_selob() => pub fn hook_add_selob(py: Python, use_bone: bool) }
        bind_python! { bpy.ops.object.hook_assign() => pub fn hook_assign(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.hook_recenter() => pub fn hook_recenter(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.hook_remove() => pub fn hook_remove(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.hook_reset() => pub fn hook_reset(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.hook_select() => pub fn hook_select(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.instance_offset_from_cursor() => pub fn instance_offset_from_cursor(py: Python) }
        bind_python! { bpy.ops.object.instance_offset_from_object() => pub fn instance_offset_from_object(py: Python) }
        bind_python! { bpy.ops.object.instance_offset_to_cursor() => pub fn instance_offset_to_cursor(py: Python) }
        bind_python! { bpy.ops.object.isolate_type_render() => pub fn isolate_type_render(py: Python) }
        bind_python! { bpy.ops.object.join() => pub fn join(py: Python) }
        bind_python! { bpy.ops.object.join_shapes() => pub fn join_shapes(py: Python) }
        bind_python! { bpy.ops.object.join_uvs() => pub fn join_uvs(py: Python) }
        bind_python! { bpy.ops.object.laplaciandeform_bind() => pub fn laplaciandeform_bind(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.light_add() => pub fn light_add(py: Python, r#type: LightType, radius: f32, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.lightprobe_add() => pub fn lightprobe_add(py: Python, r#type: &str, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.lightprobe_cache_bake() => pub fn lightprobe_cache_bake(py: Python, delay: i32, subset: &str) }
        bind_python! { bpy.ops.object.lightprobe_cache_free() => pub fn lightprobe_cache_free(py: Python) }
        bind_python! { bpy.ops.object.lineart_bake_strokes() => pub fn lineart_bake_strokes(py: Python) }
        bind_python! { bpy.ops.object.lineart_bake_strokes_all() => pub fn lineart_bake_strokes_all(py: Python) }
        bind_python! { bpy.ops.object.lineart_clear() => pub fn lineart_clear(py: Python) }
        bind_python! { bpy.ops.object.lineart_clear_all() => pub fn lineart_clear_all(py: Python) }
        bind_python! { bpy.ops.object.link_to_collection() => pub fn link_to_collection(py: Python, collection_index: i32, is_new: bool, new_collection_name: &str) }
        bind_python! { bpy.ops.object.load_background_image() => pub fn load_background_image(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.object.load_reference_image() => pub fn load_reference_image(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.object.location_clear() => pub fn location_clear(py: Python, clear_delta: bool) }
        bind_python! { bpy.ops.object.make_dupli_face() => pub fn make_dupli_face(py: Python) }
        bind_python! { bpy.ops.object.make_links_data() => pub fn make_links_data(py: Python, r#type: &str) }
        bind_python! { bpy.ops.object.make_links_scene() => pub fn make_links_scene(py: Python, scene: &str) }
        bind_python! { bpy.ops.object.make_local() => pub fn make_local(py: Python, r#type: &str) }
        bind_python! { bpy.ops.object.make_override_library() => pub fn make_override_library(py: Python, collection: i32) }
        bind_python! { bpy.ops.object.make_single_user() => pub fn make_single_user(py: Python, r#type: &str, object: bool, obdata: bool, material: bool, animation: bool, obdata_animation: bool) }
        bind_python! { bpy.ops.object.material_slot_add() => pub fn material_slot_add(py: Python) }
        bind_python! { bpy.ops.object.material_slot_assign() => pub fn material_slot_assign(py: Python) }
        bind_python! { bpy.ops.object.material_slot_copy() => pub fn material_slot_copy(py: Python) }
        bind_python! { bpy.ops.object.material_slot_deselect() => pub fn material_slot_deselect(py: Python) }
        bind_python! { bpy.ops.object.material_slot_move() => pub fn material_slot_move(py: Python, direction: &str) }
        bind_python! { bpy.ops.object.material_slot_remove() => pub fn material_slot_remove(py: Python) }
        bind_python! { bpy.ops.object.material_slot_remove_unused() => pub fn material_slot_remove_unused(py: Python) }
        bind_python! { bpy.ops.object.material_slot_select() => pub fn material_slot_select(py: Python) }
        bind_python! { bpy.ops.object.meshdeform_bind() => pub fn meshdeform_bind(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.metaball_add() => pub fn metaball_add(py: Python, r#type: &str, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.mode_set() => pub fn mode_set(py: Python, mode: ObjectMode, toggle: bool) }
        bind_python! { bpy.ops.object.modifier_add() => pub fn modifier_add(py: Python, r#type: ModifierType) }
        bind_python! { bpy.ops.object.modifier_apply() => pub fn modifier_apply(py: Python, modifier: &str, report: bool, merge_customdata: bool, single_user: bool) }
        bind_python! { bpy.ops.object.modifier_apply_as_shapekey() => pub fn modifier_apply_as_shapekey(py: Python, keep_modifier: bool, modifier: &str, report: bool) }
        bind_python! { bpy.ops.object.modifier_convert() => pub fn modifier_convert(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.modifier_copy() => pub fn modifier_copy(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.modifier_copy_to_selected() => pub fn modifier_copy_to_selected(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.modifier_move_down() => pub fn modifier_move_down(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.modifier_move_to_index() => pub fn modifier_move_to_index(py: Python, modifier: &str, index: i32) }
        bind_python! { bpy.ops.object.modifier_move_up() => pub fn modifier_move_up(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.modifier_remove() => pub fn modifier_remove(py: Python, modifier: &str, report: bool) }
        bind_python! { bpy.ops.object.modifier_set_active() => pub fn modifier_set_active(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.move_to_collection() => pub fn move_to_collection(py: Python, collection_index: i32, is_new: bool, new_collection_name: &str) }
        bind_python! { bpy.ops.object.multires_base_apply() => pub fn multires_base_apply(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.multires_external_pack() => pub fn multires_external_pack(py: Python) }
        bind_python! { bpy.ops.object.multires_external_save() => pub fn multires_external_save(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.object.multires_higher_levels_delete() => pub fn multires_higher_levels_delete(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.multires_rebuild_subdiv() => pub fn multires_rebuild_subdiv(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.multires_reshape() => pub fn multires_reshape(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.multires_subdivide() => pub fn multires_subdivide(py: Python, modifier: &str, mode: &str) }
        bind_python! { bpy.ops.object.multires_unsubdivide() => pub fn multires_unsubdivide(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.ocean_bake() => pub fn ocean_bake(py: Python, modifier: &str, free: bool) }
        bind_python! { bpy.ops.object.origin_clear() => pub fn origin_clear(py: Python) }
        bind_python! { bpy.ops.object.origin_set() => pub fn origin_set(py: Python, r#type: OriginType, center: OriginCenter) }
        bind_python! { bpy.ops.object.parent_clear() => pub fn parent_clear(py: Python, r#type: &str) }
        bind_python! { bpy.ops.object.parent_inverse_apply() => pub fn parent_inverse_apply(py: Python) }
        bind_python! { bpy.ops.object.parent_no_inverse_set() => pub fn parent_no_inverse_set(py: Python, confirm: bool, keep_transform: bool) }
        bind_python! { bpy.ops.object.parent_set() => pub fn parent_set(py: Python, r#type: &str, xmirror: bool, keep_transform: bool) }
        bind_python! { bpy.ops.object.particle_system_add() => pub fn particle_system_add(py: Python) }
        bind_python! { bpy.ops.object.particle_system_remove() => pub fn particle_system_remove(py: Python) }
        bind_python! { bpy.ops.object.paths_calculate() => pub fn paths_calculate(py: Python, display_type: &str, range: &str) }
        bind_python! { bpy.ops.object.paths_clear() => pub fn paths_clear(py: Python, only_selected: bool) }
        bind_python! { bpy.ops.object.paths_update() => pub fn paths_update(py: Python) }
        bind_python! { bpy.ops.object.paths_update_visible() => pub fn paths_update_visible(py: Python) }
        bind_python! { bpy.ops.object.pointcloud_add() => pub fn pointcloud_add(py: Python, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.posemode_toggle() => pub fn posemode_toggle(py: Python) }
        bind_python! { bpy.ops.object.quadriflow_remesh() => pub fn quadriflow_remesh(py: Python, use_mesh_symmetry: bool, use_preserve_sharp: bool, use_preserve_boundary: bool, preserve_paint_mask: bool, smooth_normals: bool, mode: &str, target_ratio: f32, target_edge_length: f32, target_faces: u32, mesh_area: f32, seed: u32) }
        bind_python! { bpy.ops.object.quick_explode() => pub fn quick_explode(py: Python, style: &str, amount: u32, frame_duration: u32, frame_start: u32, frame_end: u32, velocity: f32, fade: bool) }
        bind_python! { bpy.ops.object.quick_fur() => pub fn quick_fur(py: Python, density: &str, length: f32, radius: f32, view_percentage: f32, apply_hair_guides: bool, use_noise: bool, use_frizz: bool) }
        bind_python! { bpy.ops.object.quick_liquid() => pub fn quick_liquid(py: Python, show_flows: bool) }
        bind_python! { bpy.ops.object.quick_smoke() => pub fn quick_smoke(py: Python, style: &str, show_flows: bool) }
        bind_python! { bpy.ops.object.randomize_transform() => pub fn randomize_transform(py: Python, random_seed: u32, use_delta: bool, use_loc: bool, loc: [f32; 3], use_rot: bool, rot: [f32; 3], use_scale: bool, scale_even: bool, scale: [f32; 3]) }
        bind_python! { bpy.ops.object.reset_override_library() => pub fn reset_override_library(py: Python) }
        bind_python! { bpy.ops.object.rotation_clear() => pub fn rotation_clear(py: Python, clear_delta: bool) }
        bind_python! { bpy.ops.object.scale_clear() => pub fn scale_clear(py: Python, clear_delta: bool) }
        bind_python! { bpy.ops.object.select_all() => pub fn select_all(py: Python, action: &str) }
        bind_python! { bpy.ops.object.select_by_type() => pub fn select_by_type(py: Python, extend: bool, r#type: &str) }
        bind_python! { bpy.ops.object.select_camera() => pub fn select_camera(py: Python, extend: bool) }
        bind_python! { bpy.ops.object.select_grouped() => pub fn select_grouped(py: Python, extend: bool, r#type: &str) }
        bind_python! { bpy.ops.object.select_hierarchy() => pub fn select_hierarchy(py: Python, direction: &str, extend: bool) }
        bind_python! { bpy.ops.object.select_less() => pub fn select_less(py: Python) }
        bind_python! { bpy.ops.object.select_linked() => pub fn select_linked(py: Python, extend: bool, r#type: &str) }
        bind_python! { bpy.ops.object.select_mirror() => pub fn select_mirror(py: Python, extend: bool) }
        bind_python! { bpy.ops.object.select_more() => pub fn select_more(py: Python) }
        bind_python! { bpy.ops.object.select_pattern() => pub fn select_pattern(py: Python, pattern: &str, case_sensitive: bool, extend: bool) }
        bind_python! { bpy.ops.object.select_random() => pub fn select_random(py: Python, ratio: f32, seed: u32, action: &str) }
        bind_python! { bpy.ops.object.select_same_collection() => pub fn select_same_collection(py: Python, collection: &str) }
        bind_python! { bpy.ops.object.shade_flat() => pub fn shade_flat(py: Python) }
        bind_python! { bpy.ops.object.shade_smooth() => pub fn shade_smooth(py: Python, use_auto_smooth: bool, auto_smooth_angle: f32) }
        bind_python! { bpy.ops.object.shaderfx_add() => pub fn shaderfx_add(py: Python, r#type: &str) }
        bind_python! { bpy.ops.object.shaderfx_copy() => pub fn shaderfx_copy(py: Python, shaderfx: &str) }
        bind_python! { bpy.ops.object.shaderfx_move_down() => pub fn shaderfx_move_down(py: Python, shaderfx: &str) }
        bind_python! { bpy.ops.object.shaderfx_move_to_index() => pub fn shaderfx_move_to_index(py: Python, shaderfx: &str, index: i32) }
        bind_python! { bpy.ops.object.shaderfx_move_up() => pub fn shaderfx_move_up(py: Python, shaderfx: &str) }
        bind_python! { bpy.ops.object.shaderfx_remove() => pub fn shaderfx_remove(py: Python, shaderfx: &str, report: bool) }
        bind_python! { bpy.ops.object.shape_key_add() => pub fn shape_key_add(py: Python, from_mix: bool) }
        bind_python! { bpy.ops.object.shape_key_clear() => pub fn shape_key_clear(py: Python) }
        bind_python! { bpy.ops.object.shape_key_mirror() => pub fn shape_key_mirror(py: Python, use_topology: bool) }
        bind_python! { bpy.ops.object.shape_key_move() => pub fn shape_key_move(py: Python, r#type: &str) }
        bind_python! { bpy.ops.object.shape_key_remove() => pub fn shape_key_remove(py: Python, all: bool, apply_mix: bool) }
        bind_python! { bpy.ops.object.shape_key_retime() => pub fn shape_key_retime(py: Python) }
        bind_python! { bpy.ops.object.shape_key_transfer() => pub fn shape_key_transfer(py: Python, mode: &str, use_clamp: bool) }
        bind_python! { bpy.ops.object.simulation_nodes_cache_bake() => pub fn simulation_nodes_cache_bake(py: Python, selected: bool) }
        bind_python! { bpy.ops.object.simulation_nodes_cache_calculate_to_frame() => pub fn simulation_nodes_cache_calculate_to_frame(py: Python, selected: bool) }
        bind_python! { bpy.ops.object.simulation_nodes_cache_delete() => pub fn simulation_nodes_cache_delete(py: Python, selected: bool) }
        bind_python! { bpy.ops.object.skin_armature_create() => pub fn skin_armature_create(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.skin_loose_mark_clear() => pub fn skin_loose_mark_clear(py: Python, action: &str) }
        bind_python! { bpy.ops.object.skin_radii_equalize() => pub fn skin_radii_equalize(py: Python) }
        bind_python! { bpy.ops.object.skin_root_mark() => pub fn skin_root_mark(py: Python) }
        bind_python! { bpy.ops.object.speaker_add() => pub fn speaker_add(py: Python, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.subdivision_set() => pub fn subdivision_set(py: Python, level: u32, relative: bool) }
        bind_python! { bpy.ops.object.surfacedeform_bind() => pub fn surfacedeform_bind(py: Python, modifier: &str) }
        bind_python! { bpy.ops.object.text_add() => pub fn text_add(py: Python, radius: f32, enter_editmode: bool, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.track_clear() => pub fn track_clear(py: Python, r#type: &str) }
        bind_python! { bpy.ops.object.track_set() => pub fn track_set(py: Python, r#type: &str) }
        bind_python! { bpy.ops.object.transfer_mode() => pub fn transfer_mode(py: Python, use_flash_on_transfer: bool) }
        bind_python! { bpy.ops.object.transform_apply() => pub fn transform_apply(py: Python, location: bool, rotation: bool, scale: bool, properties: bool, isolate_users: bool) }
        bind_python! { bpy.ops.object.transform_axis_target() => pub fn transform_axis_target(py: Python) }
        bind_python! { bpy.ops.object.transform_to_mouse() => pub fn transform_to_mouse(py: Python, name: &str, session_uuid: i32, matrix: ([f32; 4], [f32; 4], [f32; 4], [f32; 4]), drop_x: i32, drop_y: i32) }
        bind_python! { bpy.ops.object.transforms_to_deltas() => pub fn transforms_to_deltas(py: Python, mode: &str, reset_values: bool) }
        bind_python! { bpy.ops.object.unlink_data() => pub fn unlink_data(py: Python) }
        bind_python! { bpy.ops.object.vertex_group_add() => pub fn vertex_group_add(py: Python) }
        bind_python! { bpy.ops.object.vertex_group_assign() => pub fn vertex_group_assign(py: Python) }
        bind_python! { bpy.ops.object.vertex_group_assign_new() => pub fn vertex_group_assign_new(py: Python) }
        bind_python! { bpy.ops.object.vertex_group_clean() => pub fn vertex_group_clean(py: Python, group_select_mode: &str, limit: f32, keep_single: bool) }
        bind_python! { bpy.ops.object.vertex_group_copy() => pub fn vertex_group_copy(py: Python) }
        bind_python! { bpy.ops.object.vertex_group_copy_to_selected() => pub fn vertex_group_copy_to_selected(py: Python) }
        bind_python! { bpy.ops.object.vertex_group_deselect() => pub fn vertex_group_deselect(py: Python) }
        bind_python! { bpy.ops.object.vertex_group_invert() => pub fn vertex_group_invert(py: Python, group_select_mode: &str, auto_assign: bool, auto_remove: bool) }
        bind_python! { bpy.ops.object.vertex_group_levels() => pub fn vertex_group_levels(py: Python, group_select_mode: &str, offset: f32, gain: f32) }
        bind_python! { bpy.ops.object.vertex_group_limit_total() => pub fn vertex_group_limit_total(py: Python, group_select_mode: &str, limit: u32) }
        bind_python! { bpy.ops.object.vertex_group_lock() => pub fn vertex_group_lock(py: Python, action: &str, mask: &str) }
        bind_python! { bpy.ops.object.vertex_group_mirror() => pub fn vertex_group_mirror(py: Python, mirror_weights: bool, flip_group_names: bool, all_groups: bool, use_topology: bool) }
        bind_python! { bpy.ops.object.vertex_group_move() => pub fn vertex_group_move(py: Python, direction: &str) }
        bind_python! { bpy.ops.object.vertex_group_normalize() => pub fn vertex_group_normalize(py: Python) }
        bind_python! { bpy.ops.object.vertex_group_normalize_all() => pub fn vertex_group_normalize_all(py: Python, group_select_mode: &str, lock_active: bool) }
        bind_python! { bpy.ops.object.vertex_group_quantize() => pub fn vertex_group_quantize(py: Python, group_select_mode: &str, steps: u32) }
        bind_python! { bpy.ops.object.vertex_group_remove() => pub fn vertex_group_remove(py: Python, all: bool, all_unlocked: bool) }
        bind_python! { bpy.ops.object.vertex_group_remove_from() => pub fn vertex_group_remove_from(py: Python, use_all_groups: bool, use_all_verts: bool) }
        bind_python! { bpy.ops.object.vertex_group_select() => pub fn vertex_group_select(py: Python) }
        bind_python! { bpy.ops.object.vertex_group_set_active() => pub fn vertex_group_set_active(py: Python, group: &str) }
        bind_python! { bpy.ops.object.vertex_group_smooth() => pub fn vertex_group_smooth(py: Python, group_select_mode: &str, factor: f32, repeat: u32, expand: f32) }
        bind_python! { bpy.ops.object.vertex_group_sort() => pub fn vertex_group_sort(py: Python, sort_type: &str) }
        bind_python! { bpy.ops.object.vertex_parent_set() => pub fn vertex_parent_set(py: Python, confirm: bool) }
        bind_python! { bpy.ops.object.vertex_weight_copy() => pub fn vertex_weight_copy(py: Python) }
        bind_python! { bpy.ops.object.vertex_weight_delete() => pub fn vertex_weight_delete(py: Python, weight_group: i32) }
        bind_python! { bpy.ops.object.vertex_weight_normalize_active_vertex() => pub fn vertex_weight_normalize_active_vertex(py: Python) }
        bind_python! { bpy.ops.object.vertex_weight_paste() => pub fn vertex_weight_paste(py: Python, weight_group: i32) }
        bind_python! { bpy.ops.object.vertex_weight_set_active() => pub fn vertex_weight_set_active(py: Python, weight_group: i32) }
        bind_python! { bpy.ops.object.visual_transform_apply() => pub fn visual_transform_apply(py: Python) }
        bind_python! { bpy.ops.object.volume_add() => pub fn volume_add(py: Python, align: Alignment, location: [f32; 3], rotation: [f32; 3], scale: [f32; 3]) }
        bind_python! { bpy.ops.object.voxel_remesh() => pub fn voxel_remesh(py: Python) }
        bind_python! { bpy.ops.object.voxel_size_edit() => pub fn voxel_size_edit(py: Python) }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.outliner.html>
// pub mod outliner {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.paint.html>
// pub mod paint {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.paintcurve.html>
// pub mod paintcurve {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.palette.html>
// pub mod palette {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.particle.html>
// pub mod particle {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.pose.html>
// pub mod pose {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.poselib.html>
// pub mod poselib {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.preferences.html>
/// Note: This module is incomplete.
pub mod preferences {
    use super::*;

    bind_python! {
        { with_gil::addon_disable as pub addon_disable(module: &str) }
        { with_gil::addon_enable as pub addon_enable(module: &str) }
        { with_gil::addon_expand as pub addon_expand(module: &str) }
        { with_gil::addon_install as pub addon_install(filepath: &Path, overwrite: bool) }
        { with_gil::addon_refresh as pub addon_refresh() }
        { with_gil::addon_remove as pub addon_remove(module: &str) }
        { with_gil::addon_show as pub addon_show(module: &str) }
        { with_gil::script_directory_add as pub script_directory_add(directory: &Path) }
        { with_gil::script_directory_remove as pub script_directory_remove(index: u32) }
        { with_gil::asset_library_add as pub asset_library_add(directory: &Path) }
        { with_gil::asset_library_remove as pub asset_library_remove(index: u32) }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.preferences.addon_disable() => pub fn addon_disable(py: Python, module: &str) }
        bind_python! { bpy.ops.preferences.addon_enable() => pub fn addon_enable(py: Python, module: &str) }
        bind_python! { bpy.ops.preferences.addon_expand() => pub fn addon_expand(py: Python, module: &str) }
        bind_python! { bpy.ops.preferences.addon_install() => pub fn addon_install(py: Python, filepath: &Path, overwrite: bool) }
        bind_python! { bpy.ops.preferences.addon_refresh() => pub fn addon_refresh(py: Python) }
        bind_python! { bpy.ops.preferences.addon_remove() => pub fn addon_remove(py: Python, module: &str) }
        bind_python! { bpy.ops.preferences.addon_show() => pub fn addon_show(py: Python, module: &str) }
        bind_python! { bpy.ops.preferences.script_directory_add() => pub fn script_directory_add(py: Python, directory: &Path) }
        bind_python! { bpy.ops.preferences.script_directory_remove() => pub fn script_directory_remove(py: Python, index: u32) }
        bind_python! { bpy.ops.preferences.asset_library_add() => pub fn asset_library_add(py: Python, directory: &Path) }
        bind_python! { bpy.ops.preferences.asset_library_remove() => pub fn asset_library_remove(py: Python, index: u32) }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.ptcache.html>
// pub mod ptcache {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.render.html>
/// Note: This module is incomplete.
pub mod render {
    use super::*;

    bind_python! {
        { with_gil::opengl as pub opengl(animation: bool, render_keyed_only: bool, sequencer: bool, write_still: bool, view_context: bool) }
        { with_gil::render as pub render(animation: bool, write_still: bool, use_viewport: bool, layer: &str, scene: &str) }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.render.opengl() => pub fn opengl(py: Python, animation: bool, render_keyed_only: bool, sequencer: bool, write_still: bool, view_context: bool) }
        bind_python! { bpy.ops.render.render() => pub fn render(py: Python, animation: bool, write_still: bool, use_viewport: bool, layer: &str, scene: &str) }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.rigidbody.html>
// pub mod rigidbody {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.scene.html>
/// Note: This module is incomplete.
pub mod scene {
    use super::*;

    bind_python! {
        { with_gil::delete as pub delete() }
        { with_gil::new as pub new(r#type: &str) }
        { with_gil::render_view_add as pub render_view_add() }
        { with_gil::render_view_remove as pub render_view_remove() }
        { with_gil::view_layer_add as pub view_layer_add(r#type: &str) }
        { with_gil::view_layer_remove as pub view_layer_remove() }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.scene.delete() => pub fn delete(py: Python) }
        bind_python! { bpy.ops.scene.new() => pub fn new(py: Python, r#type: &str) }
        bind_python! { bpy.ops.scene.render_view_add() => pub fn render_view_add(py: Python) }
        bind_python! { bpy.ops.scene.render_view_remove() => pub fn render_view_remove(py: Python) }
        bind_python! { bpy.ops.scene.view_layer_add() => pub fn view_layer_add(py: Python, r#type: &str) }
        bind_python! { bpy.ops.scene.view_layer_remove() => pub fn view_layer_remove(py: Python) }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.screen.html>
/// Note: This module is incomplete.
pub mod screen {
    use super::*;

    bind_python! {
        { with_gil::screenshot as pub screenshot(filepath: &Path) }
        { with_gil::screenshot_area as pub screenshot_area(filepath: &Path) }
    }

    pub mod with_gil {
        use super::*;

        bind_python! {bpy.ops.screen.screenshot() => pub fn screenshot(py: Python, filepath: &Path) }
        bind_python! {bpy.ops.screen.screenshot_area() => pub fn screenshot_area(py: Python, filepath: &Path) }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.script.html>
pub mod script {
    use super::*;

    bind_python! {
        { with_gil::execute_preset as pub execute_preset(filepath: &Path, menu_idname: &str) }
        { with_gil::python_file_run as pub python_file_run(filepath: &Path) }
        { with_gil::reload as pub reload() }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.script.execute_preset() => pub fn execute_preset(py: Python, filepath: &Path, menu_idname: &str) }
        bind_python! { bpy.ops.script.python_file_run() => pub fn python_file_run(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.script.reload() => pub fn reload(py: Python) }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.sculpt.html>
// pub mod sculpt {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.sculpt_curves.html>
// pub mod sculpt_curves {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.sequencer.html>
// pub mod sequencer {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.sound.html>
// pub mod sound {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.spreadsheet.html>
// pub mod spreadsheet {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.surface.html>
// pub mod surface {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.text.html>
// pub mod text {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.texture.html>
pub mod texture {
    use super::*;

    bind_python! {
        { with_gil::new as pub new() }
        { with_gil::slot_copy as pub slot_copy() }
        { with_gil::slot_paste as pub slot_paste() }
        { with_gil::slot_move as pub slot_move(r#type: &str) }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.texture.new() => pub fn new(py: Python) }
        bind_python! { bpy.ops.texture.slot_copy() => pub fn slot_copy(py: Python) }
        bind_python! { bpy.ops.texture.slot_paste() => pub fn slot_paste(py: Python) }
        bind_python! { bpy.ops.texture.slot_move() => pub fn slot_move(py: Python, r#type: &str) }
    }
}

/// <https://docs.blender.org/api/latest/bpy.ops.transform.html>
pub mod transform {
    use super::*;

    bind_python! {
        { with_gil::bbone_resize as pub bbone_resize(value: [f32; 3], orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::bend as pub bend(value: f32, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, gpencil_strokes: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        { with_gil::create_orientation as pub create_orientation(name: &str, use_view: bool, r#use: bool, overwrite: bool) }
        { with_gil::delete_orientation as pub delete_orientation() }
        { with_gil::edge_bevelweight as pub edge_bevelweight(value: f32, snap: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::edge_crease as pub edge_crease(value: f32, snap: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::edge_slide as pub edge_slide(value: f32, single_side: bool, use_even: bool, flipped: bool, use_clamp: bool, mirror: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], correct_uv: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::from_gizmo as pub from_gizmo() }
        { with_gil::mirror as pub mirror(orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], gpencil_strokes: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        { with_gil::push_pull as pub push_pull(value: f32, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        { with_gil::resize as pub resize(value: [f32; 3], mouse_dir_constraint: [f32; 3], orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], gpencil_strokes: bool, texture_space: bool, remove_on_cancel: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        { with_gil::rotate as pub rotate(value: f32, orient_axis: AxisXYZ, orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], gpencil_strokes: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        { with_gil::rotate_normal as pub rotate_normal(value: f32, orient_axis: AxisXYZ, orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::select_orientation as pub select_orientation(orientation: &str) }
        { with_gil::seq_slide as pub seq_slide(value: [f32; 2], snap: bool, view2d_edge_pan: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::shear as pub shear(value: f32, orient_axis: AxisXYZ, orient_axis_ortho: &str, orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, gpencil_strokes: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::shrink_fatten as pub shrink_fatten(value: f32, use_even_offset: bool, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::skin_resize as pub skin_resize(value: [f32; 3], orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], release_confirm: bool, use_accurate: bool) }
        { with_gil::tilt as pub tilt(value: f32, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::tosphere as pub tosphere(value: f32, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, gpencil_strokes: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        { with_gil::trackball as pub trackball(value: [f32; 2], mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, gpencil_strokes: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        { with_gil::transform as pub transform(mode: &str, value: [f32; 4], orient_axis: AxisXYZ, orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], snap_align: bool, snap_normal: [f32; 3], gpencil_strokes: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        { with_gil::translate as pub translate(value: [f32; 3], orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], snap_align: bool, snap_normal: [f32; 3], gpencil_strokes: bool, cursor_transform: bool, texture_space: bool, remove_on_cancel: bool, view2d_edge_pan: bool, release_confirm: bool, use_accurate: bool, use_automerge_and_split: bool) }
        { with_gil::vert_crease as pub vert_crease(value: f32, snap: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::vert_slide as pub vert_slide(value: f32, use_even: bool, flipped: bool, use_clamp: bool, mirror: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], correct_uv: bool, release_confirm: bool, use_accurate: bool) }
        { with_gil::vertex_random as pub vertex_random(offset: f32, uniform: f32, normal: f32, seed: u32, wait_for_input: bool) }
        { with_gil::vertex_warp as pub vertex_warp(warp_angle: f32, offset_angle: f32, min: f32, max: f32, viewmat: ([f32; 4], [f32; 4], [f32; 4], [f32; 4]), center: [f32; 3]) }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.transform.bbone_resize() => pub fn bbone_resize(py: Python, value: [f32; 3], orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.bend() => pub fn bend(py: Python, value: f32, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, gpencil_strokes: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.create_orientation() => pub fn create_orientation(py: Python, name: &str, use_view: bool, r#use: bool, overwrite: bool) }
        bind_python! { bpy.ops.transform.delete_orientation() => pub fn delete_orientation(py: Python) }
        bind_python! { bpy.ops.transform.edge_bevelweight() => pub fn edge_bevelweight(py: Python, value: f32, snap: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.edge_crease() => pub fn edge_crease(py: Python, value: f32, snap: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.edge_slide() => pub fn edge_slide(py: Python, value: f32, single_side: bool, use_even: bool, flipped: bool, use_clamp: bool, mirror: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], correct_uv: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.from_gizmo() => pub fn from_gizmo(py: Python) }
        bind_python! { bpy.ops.transform.mirror() => pub fn mirror(py: Python, orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], gpencil_strokes: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.push_pull() => pub fn push_pull(py: Python, value: f32, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.resize() => pub fn resize(py: Python, value: [f32; 3], mouse_dir_constraint: [f32; 3], orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], gpencil_strokes: bool, texture_space: bool, remove_on_cancel: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.rotate() => pub fn rotate(py: Python, value: f32, orient_axis: AxisXYZ, orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], gpencil_strokes: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.rotate_normal() => pub fn rotate_normal(py: Python, value: f32, orient_axis: AxisXYZ, orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.select_orientation() => pub fn select_orientation(py: Python, orientation: &str) }
        bind_python! { bpy.ops.transform.seq_slide() => pub fn seq_slide(py: Python, value: [f32; 2], snap: bool, view2d_edge_pan: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.shear() => pub fn shear(py: Python, value: f32, orient_axis: AxisXYZ, orient_axis_ortho: &str, orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, gpencil_strokes: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.shrink_fatten() => pub fn shrink_fatten(py: Python, value: f32, use_even_offset: bool, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.skin_resize() => pub fn skin_resize(py: Python, value: [f32; 3], orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.tilt() => pub fn tilt(py: Python, value: f32, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.tosphere() => pub fn tosphere(py: Python, value: f32, mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, gpencil_strokes: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.trackball() => pub fn trackball(py: Python, value: [f32; 2], mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, gpencil_strokes: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.transform() => pub fn transform(py: Python, mode: &str, value: [f32; 4], orient_axis: AxisXYZ, orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], snap_align: bool, snap_normal: [f32; 3], gpencil_strokes: bool, center_override: [f32; 3], release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.translate() => pub fn translate(py: Python, value: [f32; 3], orient_type: TransformOrientation, orient_matrix: [[f32; 3]; 3], orient_matrix_type: TransformOrientation, constraint_axis: [bool; 3], mirror: bool, use_proportional_edit: bool, proportional_edit_falloff: &str, proportional_size: f32, use_proportional_connected: bool, use_proportional_projected: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], snap_align: bool, snap_normal: [f32; 3], gpencil_strokes: bool, cursor_transform: bool, texture_space: bool, remove_on_cancel: bool, view2d_edge_pan: bool, release_confirm: bool, use_accurate: bool, use_automerge_and_split: bool) }
        bind_python! { bpy.ops.transform.vert_crease() => pub fn vert_crease(py: Python, value: f32, snap: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.vert_slide() => pub fn vert_slide(py: Python, value: f32, use_even: bool, flipped: bool, use_clamp: bool, mirror: bool, snap: bool, snap_elements: SnapElement, use_snap_project: bool, snap_target: &str, use_snap_self: bool, use_snap_edit: bool, use_snap_nonedit: bool, use_snap_selectable: bool, snap_point: [f32; 3], correct_uv: bool, release_confirm: bool, use_accurate: bool) }
        bind_python! { bpy.ops.transform.vertex_random() => pub fn vertex_random(py: Python, offset: f32, uniform: f32, normal: f32, seed: u32, wait_for_input: bool) }
        bind_python! { bpy.ops.transform.vertex_warp() => pub fn vertex_warp(py: Python, warp_angle: f32, offset_angle: f32, min: f32, max: f32, viewmat: ([f32; 4], [f32; 4], [f32; 4], [f32; 4]), center: [f32; 3]) }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.ui.html>
// pub mod ui {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.uilist.html>
// pub mod uilist {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.uv.html>
pub mod uv {
    use super::*;

    bind_python! {
        { with_gil::align as pub align(axis: &str) }
        { with_gil::align_rotation as pub align_rotation(method: &str, axis: &str) }
        { with_gil::average_islands_scale as pub average_islands_scale(scale_uv: bool, shear: bool) }
        { with_gil::copy as pub copy() }
        { with_gil::cube_project as pub cube_project(cube_size: f32, correct_aspect: bool, clip_to_bounds: bool, scale_to_bounds: bool) }
        { with_gil::cursor_set as pub cursor_set(location: [f32; 2]) }
        { with_gil::cylinder_project as pub cylinder_project(direction: &str, align: Alignment, pole: &str, seam: bool, radius: f32, correct_aspect: bool, clip_to_bounds: bool, scale_to_bounds: bool) }
        { with_gil::export_layout as pub export_layout(filepath: &Path, modified: bool, mode: &str, size: [u32; 2], opacity: f32) }
        { with_gil::follow_active_quads as pub follow_active_quads(mode: &str) }
        { with_gil::hide as pub hide(unselected: bool) }
        {
            #[allow(non_snake_case)]
            with_gil::lightmap_pack as pub lightmap_pack(PREF_CONTEXT: &str, PREF_PACK_IN_ONE: bool, PREF_NEW_UVLAYER: bool, PREF_BOX_DIV: u32, PREF_MARGIN_DIV: f32)
        }
        { with_gil::mark_seam as pub mark_seam(clear: bool) }
        { with_gil::minimize_stretch as pub minimize_stretch(fill_holes: bool, blend: f32, iterations: u32) }
        { with_gil::pack_islands as pub pack_islands(udim_source: &str, rotate: bool, rotate_method: &str, scale: bool, merge_overlap: bool, margin_method: &str, margin: f32, pin: bool, pin_method: &str, shape_method: &str) }
        { with_gil::paste as pub paste() }
        { with_gil::pin as pub pin(clear: bool) }
        { with_gil::project_from_view as pub project_from_view(orthographic: bool, camera_bounds: bool, correct_aspect: bool, clip_to_bounds: bool, scale_to_bounds: bool) }
        { with_gil::randomize_uv_transform as pub randomize_uv_transform(random_seed: u32, use_loc: bool, loc: [f32; 2], use_rot: bool, rot: f32, use_scale: bool, scale_even: bool, scale: [f32; 2]) }
        { with_gil::remove_doubles as pub remove_doubles(threshold: f32, use_unselected: bool) }
        { with_gil::reset as pub reset() }
        { with_gil::reveal as pub reveal(select: bool) }
        { with_gil::rip as pub rip(mirror: bool, release_confirm: bool, use_accurate: bool, location: [f32; 2]) }
        { with_gil::seams_from_islands as pub seams_from_islands(mark_seams: bool, mark_sharp: bool) }
        { with_gil::select as pub select(extend: bool, deselect: bool, toggle: bool, deselect_all: bool, select_passthrough: bool, location: [f32; 2]) }
        { with_gil::select_all as pub select_all(action: &str) }
        { with_gil::select_box as pub select_box(pinned: bool, xmin: i32, xmax: i32, ymin: i32, ymax: i32, wait_for_input: bool, mode: &str) }
        { with_gil::select_circle as pub select_circle(x: i32, y: i32, radius: u32, wait_for_input: bool, mode: &str) }
        { with_gil::select_edge_ring as pub select_edge_ring(extend: bool, location: [f32; 2]) }
        { with_gil::select_lasso as pub select_lasso(path: &Path, mode: &str) }
        { with_gil::select_less as pub select_less() }
        { with_gil::select_linked as pub select_linked() }
        { with_gil::select_linked_pick as pub select_linked_pick(extend: bool, deselect: bool, location: [f32; 2]) }
        { with_gil::select_loop as pub select_loop(extend: bool, location: [f32; 2]) }
        { with_gil::select_mode as pub select_mode(r#type: &str) }
        { with_gil::select_more as pub select_more() }
        { with_gil::select_overlap as pub select_overlap(extend: bool) }
        { with_gil::select_pinned as pub select_pinned() }
        { with_gil::select_similar as pub select_similar(r#type: &str, compare: &str, threshold: f32) }
        { with_gil::select_split as pub select_split() }
        { with_gil::shortest_path_pick as pub shortest_path_pick(use_face_step: bool, use_topology_distance: bool, use_fill: bool, skip: u32, nth: u32, offset: i32, object_index: i32, index: i32) }
        { with_gil::shortest_path_select as pub shortest_path_select(use_face_step: bool, use_topology_distance: bool, use_fill: bool, skip: u32, nth: u32, offset: i32) }
        { with_gil::smart_project as pub smart_project(angle_limit: f32, margin_method: &str, island_margin: f32, area_weight: f32, correct_aspect: bool, scale_to_bounds: bool) }
        { with_gil::snap_cursor as pub snap_cursor(target: &str) }
        { with_gil::snap_selected as pub snap_selected(target: &str) }
        { with_gil::sphere_project as pub sphere_project(direction: &str, align: Alignment, pole: &str, seam: bool, correct_aspect: bool, clip_to_bounds: bool, scale_to_bounds: bool) }
        { with_gil::unwrap as pub unwrap(method: &str, fill_holes: bool, correct_aspect: bool, use_subsurf_data: bool, margin_method: &str, margin: f32) }
        { with_gil::weld as pub weld() }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.uv.align() => pub fn align(py: Python, axis: &str) }
        bind_python! { bpy.ops.uv.align_rotation() => pub fn align_rotation(py: Python, method: &str, axis: &str) }
        bind_python! { bpy.ops.uv.average_islands_scale() => pub fn average_islands_scale(py: Python, scale_uv: bool, shear: bool) }
        bind_python! { bpy.ops.uv.copy() => pub fn copy(py: Python) }
        bind_python! { bpy.ops.uv.cube_project() => pub fn cube_project(py: Python, cube_size: f32, correct_aspect: bool, clip_to_bounds: bool, scale_to_bounds: bool) }
        bind_python! { bpy.ops.uv.cursor_set() => pub fn cursor_set(py: Python, location: [f32; 2]) }
        bind_python! { bpy.ops.uv.cylinder_project() => pub fn cylinder_project(py: Python, direction: &str, align: Alignment, pole: &str, seam: bool, radius: f32, correct_aspect: bool, clip_to_bounds: bool, scale_to_bounds: bool) }
        bind_python! { bpy.ops.uv.export_layout() => pub fn export_layout(py: Python, filepath: &Path, modified: bool, mode: &str, size: [u32; 2], opacity: f32) }
        bind_python! { bpy.ops.uv.follow_active_quads() => pub fn follow_active_quads(py: Python, mode: &str) }
        bind_python! { bpy.ops.uv.hide() => pub fn hide(py: Python, unselected: bool) }
        bind_python! {
            #[allow(non_snake_case)]
            bpy.ops.uv.lightmap_pack() => pub fn lightmap_pack(py: Python, PREF_CONTEXT: &str, PREF_PACK_IN_ONE: bool, PREF_NEW_UVLAYER: bool, PREF_BOX_DIV: u32, PREF_MARGIN_DIV: f32)
        }
        bind_python! { bpy.ops.uv.mark_seam() => pub fn mark_seam(py: Python, clear: bool) }
        bind_python! { bpy.ops.uv.minimize_stretch() => pub fn minimize_stretch(py: Python, fill_holes: bool, blend: f32, iterations: u32) }
        bind_python! { bpy.ops.uv.pack_islands() => pub fn pack_islands(py: Python, udim_source: &str, rotate: bool, rotate_method: &str, scale: bool, merge_overlap: bool, margin_method: &str, margin: f32, pin: bool, pin_method: &str, shape_method: &str) }
        bind_python! { bpy.ops.uv.paste() => pub fn paste(py: Python) }
        bind_python! { bpy.ops.uv.pin() => pub fn pin(py: Python, clear: bool) }
        bind_python! { bpy.ops.uv.project_from_view() => pub fn project_from_view(py: Python, orthographic: bool, camera_bounds: bool, correct_aspect: bool, clip_to_bounds: bool, scale_to_bounds: bool) }
        bind_python! { bpy.ops.uv.randomize_uv_transform() => pub fn randomize_uv_transform(py: Python, random_seed: u32, use_loc: bool, loc: [f32; 2], use_rot: bool, rot: f32, use_scale: bool, scale_even: bool, scale: [f32; 2]) }
        bind_python! { bpy.ops.uv.remove_doubles() => pub fn remove_doubles(py: Python, threshold: f32, use_unselected: bool) }
        bind_python! { bpy.ops.uv.reset() => pub fn reset(py: Python) }
        bind_python! { bpy.ops.uv.reveal() => pub fn reveal(py: Python, select: bool) }
        bind_python! { bpy.ops.uv.rip() => pub fn rip(py: Python, mirror: bool, release_confirm: bool, use_accurate: bool, location: [f32; 2]) }
        bind_python! { bpy.ops.uv.seams_from_islands() => pub fn seams_from_islands(py: Python, mark_seams: bool, mark_sharp: bool) }
        bind_python! { bpy.ops.uv.select() => pub fn select(py: Python, extend: bool, deselect: bool, toggle: bool, deselect_all: bool, select_passthrough: bool, location: [f32; 2]) }
        bind_python! { bpy.ops.uv.select_all() => pub fn select_all(py: Python, action: &str) }
        bind_python! { bpy.ops.uv.select_box() => pub fn select_box(py: Python, pinned: bool, xmin: i32, xmax: i32, ymin: i32, ymax: i32, wait_for_input: bool, mode: &str) }
        bind_python! { bpy.ops.uv.select_circle() => pub fn select_circle(py: Python, x: i32, y: i32, radius: u32, wait_for_input: bool, mode: &str) }
        bind_python! { bpy.ops.uv.select_edge_ring() => pub fn select_edge_ring(py: Python, extend: bool, location: [f32; 2]) }
        bind_python! { bpy.ops.uv.select_lasso() => pub fn select_lasso(py: Python, path: &Path, mode: &str) }
        bind_python! { bpy.ops.uv.select_less() => pub fn select_less(py: Python) }
        bind_python! { bpy.ops.uv.select_linked() => pub fn select_linked(py: Python) }
        bind_python! { bpy.ops.uv.select_linked_pick() => pub fn select_linked_pick(py: Python, extend: bool, deselect: bool, location: [f32; 2]) }
        bind_python! { bpy.ops.uv.select_loop() => pub fn select_loop(py: Python, extend: bool, location: [f32; 2]) }
        bind_python! { bpy.ops.uv.select_mode() => pub fn select_mode(py: Python, r#type: &str) }
        bind_python! { bpy.ops.uv.select_more() => pub fn select_more(py: Python) }
        bind_python! { bpy.ops.uv.select_overlap() => pub fn select_overlap(py: Python, extend: bool) }
        bind_python! { bpy.ops.uv.select_pinned() => pub fn select_pinned(py: Python) }
        bind_python! { bpy.ops.uv.select_similar() => pub fn select_similar(py: Python, r#type: &str, compare: &str, threshold: f32) }
        bind_python! { bpy.ops.uv.select_split() => pub fn select_split(py: Python) }
        bind_python! { bpy.ops.uv.shortest_path_pick() => pub fn shortest_path_pick(py: Python, use_face_step: bool, use_topology_distance: bool, use_fill: bool, skip: u32, nth: u32, offset: i32, object_index: i32, index: i32) }
        bind_python! { bpy.ops.uv.shortest_path_select() => pub fn shortest_path_select(py: Python, use_face_step: bool, use_topology_distance: bool, use_fill: bool, skip: u32, nth: u32, offset: i32) }
        bind_python! { bpy.ops.uv.smart_project() => pub fn smart_project(py: Python, angle_limit: f32, margin_method: &str, island_margin: f32, area_weight: f32, correct_aspect: bool, scale_to_bounds: bool) }
        bind_python! { bpy.ops.uv.snap_cursor() => pub fn snap_cursor(py: Python, target: &str) }
        bind_python! { bpy.ops.uv.snap_selected() => pub fn snap_selected(py: Python, target: &str) }
        bind_python! { bpy.ops.uv.sphere_project() => pub fn sphere_project(py: Python, direction: &str, align: Alignment, pole: &str, seam: bool, correct_aspect: bool, clip_to_bounds: bool, scale_to_bounds: bool) }
        bind_python! { bpy.ops.uv.unwrap() => pub fn unwrap(py: Python, method: &str, fill_holes: bool, correct_aspect: bool, use_subsurf_data: bool, margin_method: &str, margin: f32) }
        bind_python! { bpy.ops.uv.weld() => pub fn weld(py: Python) }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.view2d.html>
// pub mod view2d {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

// /// <https://docs.blender.org/api/latest/bpy.ops.view3d.html>
// pub mod view3d {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.wm.html>
pub mod wm {
    use super::*;

    bind_python! {
        { with_gil::fn_alembic_export as pub fn_alembic_export() -> Result<PyObject> }
        { with_gil::fn_alembic_import as pub fn_alembic_import() -> Result<PyObject> }
        { with_gil::blend_strings_utf8_validate as pub blend_strings_utf8_validate() }
        { with_gil::call_menu as pub call_menu(name: &str) }
        { with_gil::call_menu_pie as pub call_menu_pie(name: &str) }
        { with_gil::call_panel as pub call_panel(name: &str, keep_open: bool) }
        { with_gil::fn_collada_export as pub fn_collada_export() -> Result<PyObject> }
        { with_gil::fn_collada_import as pub fn_collada_import() -> Result<PyObject> }
        { with_gil::context_collection_boolean_set as pub context_collection_boolean_set(data_path_iter: &str, data_path_item: &str, r#type: &str) }
        { with_gil::context_cycle_array as pub context_cycle_array(data_path: &str, reverse: bool) }
        { with_gil::context_cycle_enum as pub context_cycle_enum(data_path: &str, reverse: bool, wrap: bool) }
        { with_gil::context_cycle_int as pub context_cycle_int(data_path: &str, reverse: bool, wrap: bool) }
        { with_gil::context_menu_enum as pub context_menu_enum(data_path: &str) }
        { with_gil::context_modal_mouse as pub context_modal_mouse(data_path_iter: &str, data_path_item: &str, header_text: &str, input_scale: f32, invert: bool, initial_x: i32) }
        { with_gil::context_pie_enum as pub context_pie_enum(data_path: &str) }
        { with_gil::context_scale_float as pub context_scale_float(data_path: &str, value: f32) }
        { with_gil::context_scale_int as pub context_scale_int(data_path: &str, value: f32, always_step: bool) }
        { with_gil::context_set_boolean as pub context_set_boolean(data_path: &str, value: bool) }
        { with_gil::context_set_enum as pub context_set_enum(data_path: &str, value: &str) }
        { with_gil::context_set_float as pub context_set_float(data_path: &str, value: f32, relative: bool) }
        { with_gil::context_set_id as pub context_set_id(data_path: &str, value: &str) }
        { with_gil::context_set_int as pub context_set_int(data_path: &str, value: i32, relative: bool) }
        { with_gil::context_set_string as pub context_set_string(data_path: &str, value: &str) }
        { with_gil::context_set_value as pub context_set_value(data_path: &str, value: &str) }
        { with_gil::context_toggle as pub context_toggle(data_path: &str, module: &str) }
        { with_gil::context_toggle_enum as pub context_toggle_enum(data_path: &str, value_1: &str, value_2: &str) }
        { with_gil::debug_menu as pub debug_menu(debug_value: i32) }
        { with_gil::doc_view as pub doc_view(doc_id: &str) }
        { with_gil::doc_view_manual as pub doc_view_manual(doc_id: &str) }
        { with_gil::doc_view_manual_ui_context as pub doc_view_manual_ui_context() }
        { with_gil::drop_blend_file as pub drop_blend_file(filepath: &Path) }
        { with_gil::fn_gpencil_export_pdf as pub fn_gpencil_export_pdf() -> Result<PyObject> }
        { with_gil::fn_gpencil_export_svg as pub fn_gpencil_export_svg() -> Result<PyObject> }
        { with_gil::fn_gpencil_import_svg as pub fn_gpencil_import_svg() -> Result<PyObject> }
        { with_gil::interface_theme_preset_add as pub interface_theme_preset_add(name: &str, remove_name: bool, remove_active: bool) }
        { with_gil::keyconfig_preset_add as pub keyconfig_preset_add(name: &str, remove_name: bool, remove_active: bool) }
        { with_gil::lib_reload as pub lib_reload(library: &str, filepath: &Path, directory: &Path, filename: &str) }
        { with_gil::memory_statistics as pub memory_statistics() }
        { with_gil::fn_obj_export as pub fn_obj_export() -> Result<PyObject> }
        { with_gil::fn_obj_import as pub fn_obj_import() -> Result<PyObject> }
        { with_gil::open_mainfile as pub open_mainfile(filepath: &Path) }
        { with_gil::operator_cheat_sheet as pub operator_cheat_sheet() }
        { with_gil::operator_defaults as pub operator_defaults() }
        { with_gil::operator_pie_enum as pub operator_pie_enum(data_path: &str, prop_string: &str) }
        { with_gil::operator_preset_add as pub operator_preset_add(name: &str, remove_name: bool, remove_active: bool, operator: &str) }
        { with_gil::owner_disable as pub owner_disable(owner_id: &str) }
        { with_gil::owner_enable as pub owner_enable(owner_id: &str) }
        { with_gil::path_open as pub path_open(filepath: &Path) }
        { with_gil::fn_ply_export as pub fn_ply_export() -> Result<PyObject> }
        { with_gil::fn_ply_import as pub fn_ply_import() -> Result<PyObject> }
        { with_gil::previews_ensure as pub previews_ensure() }
        { with_gil::properties_add as pub properties_add(data_path: &str) }
        { with_gil::properties_context_change as pub properties_context_change(context: &str) }
        { with_gil::properties_edit_value as pub properties_edit_value(data_path: &str, property_name: &str, eval_string: &str) }
        { with_gil::properties_remove as pub properties_remove(data_path: &str, property_name: &str) }
        { with_gil::quit_blender as pub quit_blender() }
        { with_gil::radial_control as pub radial_control(data_path_primary: &str, data_path_secondary: &str, use_secondary: &str, rotation_path: &str, color_path: &str, fill_color_path: &str, fill_color_override_path: &str, fill_color_override_test_path: &str, zoom_path: &str, image_id: &str, secondary_tex: bool, release_confirm: bool) }
        { with_gil::read_factory_settings as pub read_factory_settings(use_empty: bool) }
        { with_gil::read_factory_userpref as pub read_factory_userpref() }
        { with_gil::read_history as pub read_history() }
        { with_gil::read_homefile as pub read_homefile(filepath: &Path, load_ui: bool, use_splash: bool, use_factory_startup: bool, app_template: &str, use_empty: bool) }
        { with_gil::read_userpref as pub read_userpref() }
        { with_gil::recover_auto_save as pub recover_auto_save(filepath: &Path) }
        { with_gil::recover_last_session as pub recover_last_session(use_scripts: bool) }
        { with_gil::redraw_timer as pub redraw_timer(r#type: &str, iterations: u32, time_limit: f32) }
        { with_gil::revert_mainfile as pub revert_mainfile(use_scripts: bool) }
        { with_gil::save_as_mainfile as pub save_as_mainfile(filepath: &Path) }
        { with_gil::save_homefile as pub save_homefile() }
        { with_gil::save_mainfile as pub save_mainfile(filepath: &Path) }
        { with_gil::save_userpref as pub save_userpref() }
        { with_gil::search_menu as pub search_menu() }
        { with_gil::search_operator as pub search_operator() }
        { with_gil::set_stereo_3d as pub set_stereo_3d(display_mode: &str, anaglyph_type: &str, interlace_type: &str, use_interlace_swap: bool, use_sidebyside_crosseyed: bool) }
        { with_gil::splash as pub splash() }
        { with_gil::splash_about as pub splash_about() }
        { with_gil::fn_stl_import as pub fn_stl_import() -> Result<PyObject> }
        { with_gil::sysinfo as pub sysinfo(filepath: &Path) }
        { with_gil::tool_set_by_id as pub tool_set_by_id(name: &str, cycle: bool, as_fallback: bool, space_type: &str) }
        { with_gil::tool_set_by_index as pub tool_set_by_index(index: i32, cycle: bool, expand: bool, as_fallback: bool, space_type: &str) }
        { with_gil::toolbar as pub toolbar() }
        { with_gil::toolbar_fallback_pie as pub toolbar_fallback_pie() }
        { with_gil::toolbar_prompt as pub toolbar_prompt() }
        { with_gil::url_open as pub url_open(url: &str) }
        { with_gil::url_open_preset as pub url_open_preset(r#type: &str, id: &str) }
        { with_gil::fn_usd_export as pub fn_usd_export() -> Result<PyObject> }
        { with_gil::fn_usd_import as pub fn_usd_import() -> Result<PyObject> }
        { with_gil::window_close as pub window_close() }
        { with_gil::window_fullscreen_toggle as pub window_fullscreen_toggle() }
        { with_gil::window_new as pub window_new() }
        { with_gil::window_new_main as pub window_new_main() }
        { with_gil::xr_navigation_fly as pub xr_navigation_fly(mode: &str, lock_location_z: bool, lock_direction: bool, speed_frame_based: bool, speed_min: f32, speed_max: f32, speed_interpolation0: [f32; 2], speed_interpolation1: [f32; 2]) }
        { with_gil::xr_navigation_grab as pub xr_navigation_grab(lock_location: bool, lock_location_z: bool, lock_rotation: bool, lock_rotation_z: bool, lock_scale: bool) }
        { with_gil::xr_navigation_reset as pub xr_navigation_reset(location: bool, rotation: bool, scale: bool) }
        { with_gil::xr_navigation_teleport as pub xr_navigation_teleport(teleport_axes: [bool; 3], interpolation: f32, offset: f32, selectable_only: bool, distance: f32, from_viewer: bool, axis: [f32; 3], color: [f32; 4]) }
        { with_gil::xr_session_toggle as pub xr_session_toggle() }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.wm.alembic_export => pub fn fn_alembic_export(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.alembic_import => pub fn fn_alembic_import(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.blend_strings_utf8_validate() => pub fn blend_strings_utf8_validate(py: Python) }
        bind_python! { bpy.ops.wm.call_menu() => pub fn call_menu(py: Python, name: &str) }
        bind_python! { bpy.ops.wm.call_menu_pie() => pub fn call_menu_pie(py: Python, name: &str) }
        bind_python! { bpy.ops.wm.call_panel() => pub fn call_panel(py: Python, name: &str, keep_open: bool) }
        bind_python! { bpy.ops.wm.collada_export => pub fn fn_collada_export(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.collada_import => pub fn fn_collada_import(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.context_collection_boolean_set() => pub fn context_collection_boolean_set(py: Python, data_path_iter: &str, data_path_item: &str, r#type: &str) }
        bind_python! { bpy.ops.wm.context_cycle_array() => pub fn context_cycle_array(py: Python, data_path: &str, reverse: bool) }
        bind_python! { bpy.ops.wm.context_cycle_enum() => pub fn context_cycle_enum(py: Python, data_path: &str, reverse: bool, wrap: bool) }
        bind_python! { bpy.ops.wm.context_cycle_int() => pub fn context_cycle_int(py: Python, data_path: &str, reverse: bool, wrap: bool) }
        bind_python! { bpy.ops.wm.context_menu_enum() => pub fn context_menu_enum(py: Python, data_path: &str) }
        bind_python! { bpy.ops.wm.context_modal_mouse() => pub fn context_modal_mouse(py: Python, data_path_iter: &str, data_path_item: &str, header_text: &str, input_scale: f32, invert: bool, initial_x: i32) }
        bind_python! { bpy.ops.wm.context_pie_enum() => pub fn context_pie_enum(py: Python, data_path: &str) }
        bind_python! { bpy.ops.wm.context_scale_float() => pub fn context_scale_float(py: Python, data_path: &str, value: f32) }
        bind_python! { bpy.ops.wm.context_scale_int() => pub fn context_scale_int(py: Python, data_path: &str, value: f32, always_step: bool) }
        bind_python! { bpy.ops.wm.context_set_boolean() => pub fn context_set_boolean(py: Python, data_path: &str, value: bool) }
        bind_python! { bpy.ops.wm.context_set_enum() => pub fn context_set_enum(py: Python, data_path: &str, value: &str) }
        bind_python! { bpy.ops.wm.context_set_float() => pub fn context_set_float(py: Python, data_path: &str, value: f32, relative: bool) }
        bind_python! { bpy.ops.wm.context_set_id() => pub fn context_set_id(py: Python, data_path: &str, value: &str) }
        bind_python! { bpy.ops.wm.context_set_int() => pub fn context_set_int(py: Python, data_path: &str, value: i32, relative: bool) }
        bind_python! { bpy.ops.wm.context_set_string() => pub fn context_set_string(py: Python, data_path: &str, value: &str) }
        bind_python! { bpy.ops.wm.context_set_value() => pub fn context_set_value(py: Python, data_path: &str, value: &str) }
        bind_python! { bpy.ops.wm.context_toggle() => pub fn context_toggle(py: Python, data_path: &str, module: &str) }
        bind_python! { bpy.ops.wm.context_toggle_enum() => pub fn context_toggle_enum(py: Python, data_path: &str, value_1: &str, value_2: &str) }
        bind_python! { bpy.ops.wm.debug_menu() => pub fn debug_menu(py: Python, debug_value: i32) }
        bind_python! { bpy.ops.wm.doc_view() => pub fn doc_view(py: Python, doc_id: &str) }
        bind_python! { bpy.ops.wm.doc_view_manual() => pub fn doc_view_manual(py: Python, doc_id: &str) }
        bind_python! { bpy.ops.wm.doc_view_manual_ui_context() => pub fn doc_view_manual_ui_context(py: Python) }
        bind_python! { bpy.ops.wm.drop_blend_file() => pub fn drop_blend_file(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.wm.gpencil_export_pdf => pub fn fn_gpencil_export_pdf(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.gpencil_export_svg => pub fn fn_gpencil_export_svg(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.gpencil_import_svg => pub fn fn_gpencil_import_svg(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.interface_theme_preset_add() => pub fn interface_theme_preset_add(py: Python, name: &str, remove_name: bool, remove_active: bool) }
        bind_python! { bpy.ops.wm.keyconfig_preset_add() => pub fn keyconfig_preset_add(py: Python, name: &str, remove_name: bool, remove_active: bool) }
        bind_python! { bpy.ops.wm.lib_reload() => pub fn lib_reload(py: Python, library: &str, filepath: &Path, directory: &Path, filename: &str) }
        bind_python! { bpy.ops.wm.memory_statistics() => pub fn memory_statistics(py: Python) }
        bind_python! { bpy.ops.wm.obj_export => pub fn fn_obj_export(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.obj_import => pub fn fn_obj_import(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.open_mainfile() => pub fn open_mainfile(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.wm.operator_cheat_sheet() => pub fn operator_cheat_sheet(py: Python) }
        bind_python! { bpy.ops.wm.operator_defaults() => pub fn operator_defaults(py: Python) }
        bind_python! { bpy.ops.wm.operator_pie_enum() => pub fn operator_pie_enum(py: Python, data_path: &str, prop_string: &str) }
        bind_python! { bpy.ops.wm.operator_preset_add() => pub fn operator_preset_add(py: Python, name: &str, remove_name: bool, remove_active: bool, operator: &str) }
        bind_python! { bpy.ops.wm.owner_disable() => pub fn owner_disable(py: Python, owner_id: &str) }
        bind_python! { bpy.ops.wm.owner_enable() => pub fn owner_enable(py: Python, owner_id: &str) }
        bind_python! { bpy.ops.wm.path_open() => pub fn path_open(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.wm.ply_export => pub fn fn_ply_export(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.ply_import => pub fn fn_ply_import(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.previews_ensure() => pub fn previews_ensure(py: Python) }
        bind_python! { bpy.ops.wm.properties_add() => pub fn properties_add(py: Python, data_path: &str) }
        bind_python! { bpy.ops.wm.properties_context_change() => pub fn properties_context_change(py: Python, context: &str) }
        bind_python! { bpy.ops.wm.properties_edit_value() => pub fn properties_edit_value(py: Python, data_path: &str, property_name: &str, eval_string: &str) }
        bind_python! { bpy.ops.wm.properties_remove() => pub fn properties_remove(py: Python, data_path: &str, property_name: &str) }
        bind_python! { bpy.ops.wm.quit_blender() => pub fn quit_blender(py: Python) }
        bind_python! { bpy.ops.wm.radial_control() => pub fn radial_control(py: Python, data_path_primary: &str, data_path_secondary: &str, use_secondary: &str, rotation_path: &str, color_path: &str, fill_color_path: &str, fill_color_override_path: &str, fill_color_override_test_path: &str, zoom_path: &str, image_id: &str, secondary_tex: bool, release_confirm: bool) }
        bind_python! { bpy.ops.wm.read_factory_settings() => pub fn read_factory_settings(py: Python, use_empty: bool) }
        bind_python! { bpy.ops.wm.read_factory_userpref() => pub fn read_factory_userpref(py: Python) }
        bind_python! { bpy.ops.wm.read_history() => pub fn read_history(py: Python) }
        bind_python! { bpy.ops.wm.read_homefile() => pub fn read_homefile(py: Python, filepath: &Path, load_ui: bool, use_splash: bool, use_factory_startup: bool, app_template: &str, use_empty: bool) }
        bind_python! { bpy.ops.wm.read_userpref() => pub fn read_userpref(py: Python) }
        bind_python! { bpy.ops.wm.recover_auto_save() => pub fn recover_auto_save(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.wm.recover_last_session() => pub fn recover_last_session(py: Python, use_scripts: bool) }
        bind_python! { bpy.ops.wm.redraw_timer() => pub fn redraw_timer(py: Python, r#type: &str, iterations: u32, time_limit: f32) }
        bind_python! { bpy.ops.wm.revert_mainfile() => pub fn revert_mainfile(py: Python, use_scripts: bool) }
        bind_python! { bpy.ops.wm.save_as_mainfile() => pub fn save_as_mainfile(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.wm.save_homefile() => pub fn save_homefile(py: Python) }
        bind_python! { bpy.ops.wm.save_mainfile() => pub fn save_mainfile(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.wm.save_userpref() => pub fn save_userpref(py: Python) }
        bind_python! { bpy.ops.wm.search_menu() => pub fn search_menu(py: Python) }
        bind_python! { bpy.ops.wm.search_operator() => pub fn search_operator(py: Python) }
        bind_python! { bpy.ops.wm.set_stereo_3d() => pub fn set_stereo_3d(py: Python, display_mode: &str, anaglyph_type: &str, interlace_type: &str, use_interlace_swap: bool, use_sidebyside_crosseyed: bool) }
        bind_python! { bpy.ops.wm.splash() => pub fn splash(py: Python) }
        bind_python! { bpy.ops.wm.splash_about() => pub fn splash_about(py: Python) }
        bind_python! { bpy.ops.wm.stl_import => pub fn fn_stl_import(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.sysinfo() => pub fn sysinfo(py: Python, filepath: &Path) }
        bind_python! { bpy.ops.wm.tool_set_by_id() => pub fn tool_set_by_id(py: Python, name: &str, cycle: bool, as_fallback: bool, space_type: &str) }
        bind_python! { bpy.ops.wm.tool_set_by_index() => pub fn tool_set_by_index(py: Python, index: i32, cycle: bool, expand: bool, as_fallback: bool, space_type: &str) }
        bind_python! { bpy.ops.wm.toolbar() => pub fn toolbar(py: Python) }
        bind_python! { bpy.ops.wm.toolbar_fallback_pie() => pub fn toolbar_fallback_pie(py: Python) }
        bind_python! { bpy.ops.wm.toolbar_prompt() => pub fn toolbar_prompt(py: Python) }
        bind_python! { bpy.ops.wm.url_open() => pub fn url_open(py: Python, url: &str) }
        bind_python! { bpy.ops.wm.url_open_preset() => pub fn url_open_preset(py: Python, r#type: &str, id: &str) }
        bind_python! { bpy.ops.wm.usd_export => pub fn fn_usd_export(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.usd_import => pub fn fn_usd_import(py: Python) -> Result<&PyAny> }
        bind_python! { bpy.ops.wm.window_close() => pub fn window_close(py: Python) }
        bind_python! { bpy.ops.wm.window_fullscreen_toggle() => pub fn window_fullscreen_toggle(py: Python) }
        bind_python! { bpy.ops.wm.window_new() => pub fn window_new(py: Python) }
        bind_python! { bpy.ops.wm.window_new_main() => pub fn window_new_main(py: Python) }
        bind_python! { bpy.ops.wm.xr_navigation_fly() => pub fn xr_navigation_fly(py: Python, mode: &str, lock_location_z: bool, lock_direction: bool, speed_frame_based: bool, speed_min: f32, speed_max: f32, speed_interpolation0: [f32; 2], speed_interpolation1: [f32; 2]) }
        bind_python! { bpy.ops.wm.xr_navigation_grab() => pub fn xr_navigation_grab(py: Python, lock_location: bool, lock_location_z: bool, lock_rotation: bool, lock_rotation_z: bool, lock_scale: bool) }
        bind_python! { bpy.ops.wm.xr_navigation_reset() => pub fn xr_navigation_reset(py: Python, location: bool, rotation: bool, scale: bool) }
        bind_python! { bpy.ops.wm.xr_navigation_teleport() => pub fn xr_navigation_teleport(py: Python, teleport_axes: [bool; 3], interpolation: f32, offset: f32, selectable_only: bool, distance: f32, from_viewer: bool, axis: [f32; 3], color: [f32; 4]) }
        bind_python! { bpy.ops.wm.xr_session_toggle() => pub fn xr_session_toggle(py: Python) }
    }
}

// /// <https://docs.blender.org/api/latest/bpy.ops.workspace.html>
// pub mod workspace {
//     use super::*;

//     bind_python! {}

//     pub mod with_gil {
//         use super::*;

//         bind_python! {}
//     }
// }

/// <https://docs.blender.org/api/latest/bpy.ops.world.html>
pub mod world {
    use super::*;

    bind_python! {
        { with_gil::new as pub new() -> Result<PyObject> }
    }

    pub mod with_gil {
        use super::*;

        bind_python! { bpy.ops.world.new() => pub fn new(py: Python) -> Result<&PyAny> }
    }
}
