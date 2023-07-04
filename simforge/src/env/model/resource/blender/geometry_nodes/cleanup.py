#!/usr/bin/env python3
from __future__ import annotations

# Please, manually adjust the last tested (and working) Blender version for this script
LAST_TESTED_VERSION: Tuple(int, int, int) = (3, 1, 2)

import enum
import json
import os
import sys
from os import path
from typing import Any, Optional, TextIO, Tuple

# Raise an informative error in case the script is run outside Python env of Blender
try:
    import bpy
except ImportError as err:
    raise ImportError(
        "Python module of Blender 'bpy' not found! Please, execute this script inside "
        "a Blender environment (e.g. copy-paste into Scripting tab)."
    ) from err

DEFAULT_KWARGS = {
    "input_dir": "data/input",
    "output_dir": "data/output",
    "scales_json": "data/scales.json",
    "process_only_models_with_scale": True,
}


def _print_bpy(msg: Any, file: Optional[TextIO] = sys.stdout, *args, **kwargs):
    """
    Helper print function that also provides output inside the Blender console,
    in addition to the system console.
    """

    print(msg, file=file, *args, **kwargs)
    for window in bpy.context.window_manager.windows:
        for area in window.screen.areas:
            if area.type == "CONSOLE":
                bpy.ops.console.scrollback_append(
                    {"window": window, "screen": window.screen, "area": area},
                    text=str(msg),
                    type="ERROR" if file == sys.stderr else "OUTPUT",
                )


@enum.unique
class ExportFormat(enum.Enum):
    """
    Helper enum of supported mesh file formats coupled with their configured
    exporters.
    """

    COLLADA = enum.auto()
    STL = enum.auto()
    WAVEFRONT = enum.auto()

    def export(self, filepath: str, scale: Optional[float] = None) -> str:
        """
        Use Blender exporter of the corresponding mesh format. The desired
        `filepath` might be adjusted to include the appropriate file extension. Upon
        success, the absolute filepath of the exported mesh is returned. Note, that
        only the selected mesh object(s) will be exported.
        """

        model_scale = scale if scale is not None else 1.0

        # Make sure the file has the correct extension
        if not filepath.endswith(self.extension):
            # Truncate incorrect extension(s) if there are any
            split_path = path.basename(filepath).split(".")
            if len(split_path) > 1:
                filepath = path.join(path.dirname(filepath), split_path[0])
            # Append the correct extension
            filepath += self.extension
        filepath = path.abspath(filepath)
        os.makedirs(name=path.dirname(filepath), exist_ok=True)

        # Export with Blender based on the file format
        if self.COLLADA == self:
            bpy.ops.wm.collada_export(
                filepath=filepath,
                check_existing=False,
                filter_blender=False,
                filter_backup=False,
                filter_image=False,
                filter_movie=False,
                filter_python=False,
                filter_font=False,
                filter_sound=False,
                filter_text=False,
                filter_archive=False,
                filter_btx=False,
                filter_collada=True,
                filter_alembic=False,
                filter_usd=False,
                filter_volume=False,
                filter_folder=True,
                filter_blenlib=False,
                filemode=8,
                display_type="DEFAULT",
                sort_method="DEFAULT",
                prop_bc_export_ui_section="main",
                apply_modifiers=True,
                export_mesh_type=0,
                export_mesh_type_selection="view",
                export_global_forward_selection="Y",
                export_global_up_selection="Z",
                apply_global_orientation=False,
                selected=True,
                include_children=False,
                include_armatures=False,
                include_shapekeys=False,
                deform_bones_only=False,
                include_animations=False,
                include_all_actions=False,
                export_animation_type_selection="sample",
                sampling_rate=1,
                keep_smooth_curves=False,
                keep_keyframes=False,
                keep_flat_curves=False,
                active_uv_only=False,
                use_texture_copies=True,
                triangulate=True,
                use_object_instantiation=True,
                use_blender_profile=True,
                sort_by_name=False,
                export_object_transformation_type=0,
                export_object_transformation_type_selection="matrix",
                export_animation_transformation_type=0,
                export_animation_transformation_type_selection="matrix",
                open_sim=False,
                limit_precision=False,
                keep_bind_info=False,
            )
        elif self.STL == self:
            bpy.ops.export_mesh.stl(
                filepath=filepath,
                use_selection=True,
                use_mesh_modifiers=True,
            )
        elif self.WAVEFRONT == self:
            bpy.ops.wm.obj_export(
                filepath=filepath,
                check_existing=False,
                filter_blender=False,
                filter_backup=False,
                filter_image=False,
                filter_movie=False,
                filter_python=False,
                filter_font=False,
                filter_sound=False,
                filter_text=False,
                filter_archive=False,
                filter_btx=False,
                filter_collada=False,
                filter_alembic=False,
                filter_usd=False,
                filter_obj=True,
                filter_volume=False,
                filter_folder=True,
                filter_blenlib=False,
                filemode=8,
                display_type="DEFAULT",
                sort_method="DEFAULT",
                export_animation=False,
                start_frame=-2147483648,
                end_frame=2147483647,
                forward_axis="NEGATIVE_Y",
                up_axis="Z",
                global_scale=model_scale,
                apply_modifiers=True,
                export_eval_mode="DAG_EVAL_VIEWPORT",
                export_selected_objects=False,
                export_uv=False,
                export_normals=True,
                export_colors=False,
                export_materials=False,
                export_pbr_extensions=False,
                path_mode="AUTO",
                export_triangulated_mesh=False,
                export_curves_as_nurbs=False,
                export_object_groups=False,
                export_material_groups=False,
                export_vertex_groups=False,
                export_smooth_groups=False,
                smooth_group_bitflags=False,
            )
        else:
            raise ValueError(f"Filetype '{self}' is not supported for export.")

        return filepath

    @classmethod
    def from_str(cls, filetype_str: str) -> ExportFormat:
        """
        Return ExportFormat that corresponds with a matched `filetype_str` string.
        """

        filetype_str = filetype_str.strip().upper()
        if "COLLADA" in filetype_str or "DAE" in filetype_str:
            return cls.COLLADA
        elif "STL" in filetype_str:
            return cls.STL
        elif "WAVEFRONT" in filetype_str or "OBJ" in filetype_str:
            return cls.WAVEFRONT
        else:
            raise ValueError(f"Unknown '{filetype_str}' filetype.")

    @classmethod
    def default_visual(cls) -> ExportFormat:
        """
        Return the default filetype for visual mesh geometry.
        """

        return cls.COLLADA

    @classmethod
    def default_collision(cls) -> ExportFormat:
        """
        Return the default filetype for collision mesh geometry.
        """

        return cls.STL

    @property
    def extension(self) -> str:
        """
        Return file extension of the corresponding filetype.
        """

        if self.COLLADA == self:
            return ".dae"
        elif self.STL == self:
            return ".stl"
        elif self.WAVEFRONT == self:
            return ".obj"
        else:
            raise ValueError(f"Unknown extension for '{self}' filetype.")


def process(
    filepath_input: str,
    filepath_output: str,
    scales_json: Optional[str] = None,
    process_only_models_with_scale: bool = False,
    exporter: ExportFormat = ExportFormat.WAVEFRONT,
):
    # Get object scale
    object_id = os.path.splitext(os.path.basename(filepath_input))[0]

    # Search scale in json file
    model_scale = None
    if scales_json is not None:
        with open(scales_json, "r") as f:
            scales = json.load(f)
        if object_id in scales:
            model_scale = scales[object_id]

    if process_only_models_with_scale and model_scale is None:
        return
    elif model_scale is None:
        model_scale = 1.0

    _print_bpy(f"Processing object_id {object_id} (scale: {model_scale})")

    # Import object
    bpy.ops.wm.obj_import(filepath=filepath_input)

    # Clean up the model
    bpy.ops.object.editmode_toggle()
    bpy.ops.mesh.remove_doubles(use_unselected=True)
    bpy.ops.mesh.tris_convert_to_quads()
    bpy.ops.mesh.normals_make_consistent()

    # Center it
    bpy.ops.object.editmode_toggle()
    bpy.ops.object.origin_set(type="GEOMETRY_ORIGIN", center="BOUNDS")

    # Scale it
    bpy.ops.transform.resize(value=(model_scale, model_scale, model_scale))

    # Export it
    exporter.export(filepath=filepath_output)

    # Remove it
    bpy.ops.object.delete(use_global=False, confirm=False)


def process_all(
    input_dir: str,
    output_dir: Optional[str] = None,
    file_glob: str = "*.obj",
    **kwargs,
):
    """
    Process all files in the input directory.
    """

    import glob

    input_dir = path.abspath(input_dir)
    input_files = glob.glob(path.join(input_dir, "**", file_glob), recursive=True)

    for input_file in input_files:
        output_file = path.join(output_dir, path.relpath(input_file, input_dir))

        process(
            filepath_input=input_file,
            filepath_output=output_file,
            **kwargs,
        )


def main(**kwargs):
    # Warn the user in case an untested version of Blender is used
    if (
        bpy.app.version[0] != LAST_TESTED_VERSION[0]
        or bpy.app.version[1] < LAST_TESTED_VERSION[1]
    ):
        _print_bpy(
            f"Warn: Untested version of Blender detected ({bpy.app.version_string})! "
            "This script might not work as originally intended. Please consider using "
            f"version [>={LAST_TESTED_VERSION[0]}.{LAST_TESTED_VERSION[1]}].",
            file=sys.stderr,
        )

    # Update default keyword arguments with parsed arguments
    export_kwargs = DEFAULT_KWARGS
    export_kwargs.update(kwargs)

    ### Generate a dataset of procedural models
    process_all(**export_kwargs)


if __name__ == "__main__":
    kwargs = {
        arg.split("=")[0]: arg.split("=")[1] for arg in sys.argv[1:] if "=" in arg
    }
    main(**kwargs)
