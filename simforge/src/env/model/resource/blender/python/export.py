#!/usr/bin/env -S blender --python
from __future__ import annotations

import enum
import os
import random
import shutil
import sys
from os import path
from types import ModuleType
from typing import Any, Dict, Iterable, List, Optional, TextIO, Tuple, Union
from xml.dom import minidom
from xml.etree import ElementTree

# Last tested and working version of Blender for this script (MAJOR, MINOR)
LAST_WORKING_VERSION: Tuple(int, int) = (3, 2)

### Default script parameters (adjustable via CLI arguments)
## Parameters for SDF model exporter `sdf_model_exporter`
OUTPUT_DIR: str = path.join(os.getcwd(), "sdf_models")
MODEL_VERSION: Optional[int] = None
## Parameters for procedural dataset generator `procedural_dataset_generator`
FIRST_SEED: int = 0
NUMBER_OF_VARIANTS: int = 8

### Default model-specific parameters (adjustable via CLI arguments)
## Default level of detail for exported geometry, e.g. subdivision level
DETAIL_LEVEL_VISUAL: int = 1
DETAIL_LEVEL_COLLISION: int = 0
## Default objects to ignore while exporting visual/collision geometry, even if selected
IGNORE_OBJECTS_VISUAL: List[str] = []
IGNORE_OBJECTS_COLLISION: List[str] = []
## Default source of textures for the model
# Options: "collada" == "dae" | "wavefront" == "obj" | "stl"
FILETYPE_VISUAL: str = "wavefront"
FILETYPE_COLLISION: str = "stl"
## Default source of textures for the model
# If true, symbolic links will be created for all textures instead of copies
SYMLINK_EXTERNAL_TEXTURES: bool = True
# Options: "none" | "path"
TEXTURE_SOURCE_MODE: str = "none"
TEXTURE_SOURCE_VALUE: Optional[str] = None
MATERIAL_TEXTURE_DIFFUSE: Optional[Tuple[float, float, float]] = (1.0, 1.0, 1.0)
MATERIAL_TEXTURE_SPECULAR: Optional[Tuple[float, float, float]] = (0.2, 0.2, 0.2)
## Default inertial and dynamic properties of exported models
# If true, the model is immovable and it won't be updated by physics engine
STATIC: bool = False
# Options: "none" | "density" | "random_density" | "mass" | "random_mass"
INERTIAL_ESTIMATION_MODE: str = "none"
INERTIAL_ESTIMATION_VALUE: Optional[List[float]] = None
# (Random) coefficient of the surface friction (equal in both directions)
FRICTION_COEFFICIENT: List[float] = [1.0]

### Default keyword arguments for additional parameters (overwritten by CLI arguments)
DEFAULT_KWARGS: Any = {}


class sdf_model_exporter(ModuleType):
    """
    Blender exporter of objects as SDF models.

    Note: This class is designed as a "module class" to enable simple copy-pasting
    among Blender projects and environments, i.e. methods do not require an instance
    during their call while still supporting inheritance.
    """

    ## Directory structure compatible with Gazebo Fuel
    MODEL_ROOT: str = ""
    BASENAME_SDF: str = path.join(MODEL_ROOT, "model.sdf")
    BASENAME_SDF_MODEL_CONFIG: str = path.join(MODEL_ROOT, "model.config")
    DIRNAME_MESHES: str = path.join(MODEL_ROOT, "meshes")
    DIRNAME_MESHES_VISUAL: str = path.join(DIRNAME_MESHES, "visual")
    DIRNAME_MESHES_COLLISION: str = path.join(DIRNAME_MESHES, "collision")
    DIRNAME_MATERIALS: str = path.join(MODEL_ROOT, "materials")
    DIRNAME_TEXTURES: str = path.join(DIRNAME_MATERIALS, "textures")
    DIRNAME_THUMBNAILS: str = path.join(MODEL_ROOT, "thumbnails")

    # Targeted version of SDF
    SDF_VERSION: str = "1.9"

    # @enum.unique
    # class TextureSource(enum.Enum):
    #     """
    #     Helper enum of possible sources for textures. Each source should provide a path
    #     to searchable directory with the following structure (each texture type is
    #     optional and image format must be supported by Gazebo):
    #     ├── ./
    #         ├── texture_0/
    #             ├── *albedo*.png || *color*.png
    #             ├── *normal*.png
    #             ├── *roughness*.png
    #             └── *specular*.png || *metalness*.png
    #         ├── ...
    #         └── texture_n/
    #     Alternatively, it can point to a directory that directly contains textures and
    #     no other subdirectories.
    #     """

    #     NONE = enum.auto()
    #     BLENDER_MODEL = enum.auto()
    #     FILEPATH = enum.auto()
    #     ONLINE = enum.auto()

    #     def get_path(self, value: Optional[str] = None) -> Optional[str]:
    #         """
    #         Return a path to a directory with PBR textures.
    #         """

    #         if self.NONE == self:
    #             return None
    #         elif self.BLENDER_MODEL == self:
    #             return path.abspath(self._generate_baked_textures())
    #         elif self.FILEPATH == self:
    #             if not value or not path.isdir(value):
    #                 raise ValueError(
    #                     f"Value '{value}' is an invalid path to a directory with "
    #                     "textures."
    #                 )
    #             return path.abspath(value)
    #         elif self.ONLINE == self:
    #             return path.abspath(self._pull_online_textures(value))
    #         else:
    #             raise ValueError(f"Texture source '{self}' is not supported.")

    #     def is_enabled(self) -> bool:
    #         """
    #         Returns true if textures are enabled.
    #         """

    #         return not self.NONE == self

    #     @classmethod
    #     def from_str(cls, source_str: str) -> sdf_model_exporter.TextureSource:
    #         """
    #         Return TextureSource that corresponds with a matched `source_str` string.
    #         """

    #         source_str = source_str.strip().upper()
    #         if not source_str or "NONE" in source_str:
    #             return cls.NONE
    #         elif "BLENDER" in source_str:
    #             return cls.BLENDER_MODEL
    #         elif "PATH" in source_str:
    #             return cls.FILEPATH
    #         elif "ONLINE" in source_str:
    #             return cls.ONLINE
    #         else:
    #             raise ValueError(f"Unknown '{source_str}' texture source.")

    #     @classmethod
    #     def default(cls) -> sdf_model_exporter.TextureSource:
    #         """
    #         Return the default texture source.
    #         """

    #         return cls.from_str(TEXTURE_SOURCE_MODE)

    #     def _generate_baked_textures(
    #         cls,
    #     ) -> str:
    #         """
    #         Bake PBR textures for the model and return a path to a directory that
    #         contains them.
    #         """

    #         # TODO[feature]: Implement baking of textures from Blender materials
    #         return NotImplementedError("Baking of textures is not yet implemented!")

    #     def _pull_online_textures(
    #         cls,
    #         value: Optional[Any] = None,
    #     ) -> str:
    #         """
    #         Get PBR textures from an online source.
    #         """

    #         # TODO[feature]: Add option for pulling PBR textures from an online source
    #         return NotImplementedError(
    #             "Getting textures from an online source is not yet implemented!"
    #         )

    # @enum.unique
    # class InertialEstimator(enum.Enum):
    #     """
    #     Helper enum for estimating inertial properties of a model.
    #     """

    #     ## Modes of estimation
    #     NONE = enum.auto()
    #     DENSITY = enum.auto()
    #     RANDOM_DENSITY = enum.auto()
    #     MASS = enum.auto()
    #     RANDOM_MASS = enum.auto()

    #     def estimate_inertial_properties(
    #         self,
    #         analysed_mesh_filepath: str,
    #         value: List[float],
    #     ) -> Dict[
    #         str,
    #         Union[
    #             float,
    #             Tuple[float, float, float],
    #             Tuple[
    #                 Tuple[float, float, float],
    #                 Tuple[float, float, float],
    #                 Tuple[float, float, float],
    #             ],
    #         ],
    #     ]:
    #         """
    #         Estimate inertial properties of the mesh assuming uniform density.
    #         """

    #         # Try to import trimesh or try to install it within the Python environment
    #         # Note: This step might throw an exception if it is not possible
    #         # TODO[enhancement]: Add other methods for estimating inertial properties
    #         self._try_install_trimesh()
    #         import trimesh

    #         # Load the mesh
    #         mesh = trimesh.load(
    #             analysed_mesh_filepath, force="mesh", ignore_materials=True
    #         )

    #         # Extract or sample a floating point value from the input
    #         value = self.sample_value(value)

    #         # Set the density (either via density or mass)
    #         if self.DENSITY == self or self.RANDOM_DENSITY == self:
    #             mesh.density = value
    #         elif self.MASS == self or self.RANDOM_MASS == self:
    #             mesh.density = value / mesh.volume
    #         else:
    #             raise ValueError(
    #                 f"Mode for estimation of inertial properties '{self}'  is not "
    #                 "supported."
    #             )

    #         return {
    #             "mass": mesh.mass,
    #             "inertia": mesh.moment_inertia,
    #             "centre_of_mass": mesh.center_mass,
    #         }

    #     def sample_value(self, value: Optional[List[float]] = None) -> Optional[float]:
    #         """
    #         Extract or sample a value that should be used when estimating inertial
    #         properties.
    #         """

    #         if self.NONE == self:
    #             return None
    #         elif self.DENSITY == self or self.MASS == self:
    #             if not value or (isinstance(value, Iterable) and len(value) != 1):
    #                 raise ValueError(
    #                     "Exactly a single value must be provided when estimating "
    #                     "inertial properties with either target density of mass."
    #                 )
    #             return value[0] if isinstance(value, Iterable) else value
    #         elif self.RANDOM_DENSITY == self or self.RANDOM_MASS == self:
    #             if not value or (isinstance(value, Iterable) and len(value) != 2):
    #                 raise ValueError(
    #                     "A range with two values (MIN and MAX) must be provided when "
    #                     "sampling a random density of mass during estimation of "
    #                     "inertial properties."
    #                 )
    #             return random.uniform(value[0], value[1])
    #         else:
    #             raise ValueError(
    #                 f"Mode for estimation of inertial properties '{self}'  is not "
    #                 "supported."
    #             )

    #     def is_enabled(self) -> bool:
    #         """
    #         Returns true if estimation of inertial properties is enabled.
    #         """

    #         return not self.NONE == self

    #     @classmethod
    #     def from_str(cls, source_str: str) -> sdf_model_exporter.InertialEstimator:
    #         """
    #         Return InertialEstimator that corresponds with a matched `source_str`
    #         string.
    #         """

    #         source_str = source_str.strip().upper()
    #         if not source_str or "NONE" in source_str:
    #             return cls.NONE
    #         elif "RANDOM" in source_str:
    #             if "DENSITY" in source_str:
    #                 return cls.RANDOM_DENSITY
    #             elif "MASS" in source_str:
    #                 return cls.RANDOM_MASS
    #         elif "DENSITY" in source_str:
    #             return cls.DENSITY
    #         elif "MASS" in source_str:
    #             return cls.MASS
    #         else:
    #             raise ValueError(
    #                 f"Unknown '{source_str}' mode for estimation of inertial "
    #                 "properties."
    #             )

    #     @classmethod
    #     def default(cls) -> sdf_model_exporter.InertialEstimator:
    #         """
    #         Return the default mode for estimating inertial properties.
    #         """

    #         return cls.from_str(INERTIAL_ESTIMATION_MODE)

    #     @classmethod
    #     def _try_install_trimesh(cls):
    #         """
    #         Return the default mode for estimating inertial properties.
    #         """

    #         try:
    #             import trimesh
    #         except ImportError as err:
    #             import site
    #             import subprocess

    #             cls._print_bpy(
    #                 "Warn: Python module 'trimesh' could not found! This module is "
    #                 "necessary to estimate inertial properties of objects. Attempting "
    #                 "to install the module automatically via 'pip'...",
    #                 file=sys.stderr,
    #             )
    #             try:
    #                 subprocess.check_call([sys.executable, "-m", "ensurepip", "--user"])
    #                 subprocess.check_call(
    #                     [
    #                         sys.executable,
    #                         "-m",
    #                         "pip",
    #                         "install",
    #                         "--upgrade",
    #                         "trimesh",
    #                         "pycollada",
    #                         "--target",
    #                         str(site.getsitepackages()[0]),
    #                     ]
    #                 )
    #                 import trimesh
    #             except subprocess.CalledProcessError as err:
    #                 err_msg = (
    #                     "Python module 'trimesh' cannot be installed automatically! To "
    #                     "enable estimation of inertial properties, please install the "
    #                     "module manually (within Blender's Python environment) or use "
    #                     "the Python environment of your system (by passing Blender "
    #                     "option `--python-use-system-env`). Alternatively, you can "
    #                     "disable the estimation of inertial properties via script "
    #                     "argument `--inertial-estimation-mode none`."
    #                 )
    #                 cls._print_bpy(
    #                     f"Err: {err_msg}",
    #                     file=sys.stderr,
    #                 )
    #                 raise ImportError(err_msg) from err

    @classmethod
    def export(
        cls,
        output_dir: Optional[str] = OUTPUT_DIR,
        model_version: Optional[int] = MODEL_VERSION,
        model_name_prefix: str = "",
        model_name_suffix: str = "",
        filetype_visual: Union[ExportFormat, str] = ExportFormat.default_visual(),
        filetype_collision: Union[ExportFormat, str] = ExportFormat.default_collision(),
        detail_level_visual: int = DETAIL_LEVEL_VISUAL,
        detail_level_collision: int = DETAIL_LEVEL_COLLISION,
        ignore_objects_visual: List[str] = IGNORE_OBJECTS_VISUAL,
        ignore_objects_collision: List[str] = IGNORE_OBJECTS_COLLISION,
        symlink_external_textures: bool = SYMLINK_EXTERNAL_TEXTURES,
        texture_source_mode: Union[TextureSource, str] = TextureSource.default(),
        texture_source_value: Optional[str] = TEXTURE_SOURCE_VALUE,
        material_texture_diffuse: Optional[
            Tuple[float, float, float]
        ] = MATERIAL_TEXTURE_DIFFUSE,
        material_texture_specular: Optional[
            Tuple[float, float, float]
        ] = MATERIAL_TEXTURE_SPECULAR,
        static: bool = STATIC,
        inertial_estimation_mode: Union[
            InertialEstimator, str
        ] = InertialEstimator.default(),
        inertial_estimation_value: Optional[List[float]] = INERTIAL_ESTIMATION_VALUE,
        inertial_estimation_use_collision_mesh: bool = True,
        friction_coefficient: Optional[
            Union[float, Tuple[float, float]]
        ] = FRICTION_COEFFICIENT,
        generate_thumbnails: bool = True,
        **kwargs,
    ):
        """
        The primary function enables exporting of a single SDF model.
        """

        # Store the list of originally selected objects
        selected_objects_original = bpy.context.selected_objects
        # Create a list of objects to process
        if selected_objects_original:
            # Use currently selected objects if any is selected
            objects_to_process = selected_objects_original
        else:
            # Otherwise, use all objects if nothing is selected
            objects_to_process = bpy.context.selectable_objects

        # Separate different object types to process them differently
        # Note: Not all types are currently supported by this script
        # TODO[feature]: Support exporting of cameras and lights as SDF entities
        meshes_to_process = cameras_to_process = lights_to_process = []
        for obj in objects_to_process:
            if obj.type == "MESH":
                meshes_to_process.append(obj)
                cls._print_bpy(
                    f"Info: Processing mesh '{obj.name}'...",
                )
            # elif obj.type == "CAMERA":
            #     cameras_to_process.append(obj)
            #     cls._print_bpy(
            #         f"Info: Processing camera '{obj.name}'...",
            #     )
            # elif obj.type == "LIGHT":
            #     lights_to_process.append(obj)
            #     cls._print_bpy(
            #         f"Info: Processing light '{obj.name}'...",
            #     )
            else:
                cls._print_bpy(
                    f"Warn: Blender object '{obj.name}' with type '{obj.type}' will "
                    "not be processed.",
                    file=sys.stderr,
                )

        # Determine name of the exported model
        if len(meshes_to_process) == 0:
            raise EnvironmentError("Blender scene has no mesh models to export.")
        elif len(meshes_to_process) == 1:
            # Use object name as the model name if there is only one
            model_name = meshes_to_process[0].name
        else:
            # Use the project name as a joint model name if there are multiple meshes
            model_name = bpy.path.basename(bpy.data.filepath).split(".")[0]
        # Add prefix and suffix if desired
        model_name = f"{model_name_prefix}{model_name}{model_name_suffix}"

        # If output directory is not set (None), use the default Fuel model path
        if output_dir is None:
            output_dir = path.join(
                os.environ.get(
                    "GZ_FUEL_CACHE_PATH",
                    default=path.join(path.expanduser("~"), ".gazebo", "fuel"),
                ),
                "fuel.gazebosim.org",
                os.getlogin(),
                "models",
            )
            # Fuel requires model versioning, therefore, default to the next available
            # version if the model already exists (begins with version 1)
            if model_version is None:
                model_version = -1

        # Get the absolute path and create the directory if it does not already exist
        output_dir = path.abspath(output_dir)
        os.makedirs(name=output_dir, exist_ok=True)

        # Get a versioned model path (if desired)
        output_path = cls._try_get_versioned_model_path(
            output_dir=output_dir,
            model_name=model_name,
            model_version=model_version,
        )

        # Store all data necessary for SDF creation inside a dictionary
        sdf_data = {}

        # Process and export meshes
        exported_meshes = cls._process_meshes(
            meshes_to_process=meshes_to_process,
            output_path=output_path,
            model_name=model_name,
            filetype_visual=filetype_visual,
            filetype_collision=filetype_collision,
            detail_level_visual=detail_level_visual,
            detail_level_collision=detail_level_collision,
            ignore_objects_visual=ignore_objects_visual,
            ignore_objects_collision=ignore_objects_collision,
        )
        sdf_data.update(exported_meshes)

        # Sample textures
        texture_source = (
            texture_source_mode
            if isinstance(texture_source_mode, cls.TextureSource)
            else cls.TextureSource.from_str(texture_source_mode)
        )
        if texture_source.is_enabled():
            textures_dirpath = texture_source.get_path(texture_source_value)
            textures = cls._sample_textures(textures_dirpath=textures_dirpath)
            sdf_data.update(textures)

        # Estimate inertial properties (if enabled)
        if not static:
            inertial_estimator = (
                inertial_estimation_mode
                if isinstance(inertial_estimation_mode, cls.InertialEstimator)
                else cls.InertialEstimator.from_str(inertial_estimation_mode)
            )
            if inertial_estimator.is_enabled():
                analysis_mesh_filepath = path.join(
                    output_path,
                    exported_meshes["filepath_mesh_collision"]
                    if inertial_estimation_use_collision_mesh
                    else exported_meshes["filepath_mesh_visual"],
                )
                inertial_properties = inertial_estimator.estimate_inertial_properties(
                    analysed_mesh_filepath=analysis_mesh_filepath,
                    value=inertial_estimation_value,
                )
                sdf_data.update(inertial_properties)

        # Write data into an SDF file
        cls._generate_sdf_file(
            output_path=output_path,
            model_name=model_name,
            static=static,
            friction_coefficient=friction_coefficient,
            symlink_external_textures=symlink_external_textures,
            material_texture_diffuse=material_texture_diffuse,
            material_texture_specular=material_texture_specular,
            **sdf_data,
        )

        # Create a corresponding config file for the SDF model
        cls._generate_model_config_file(output_path=output_path, model_name=model_name)

        # Render few images to generate thumbnails
        if not bpy.app.background and generate_thumbnails:
            cls._generate_thumbnails(output_path=output_path)

        cls._print_bpy(
            f"Info: Model '{model_name}' exported to 'file://{output_path}'."
        )

        # Select the original objects again to keep the UI (almost) the same
        bpy.ops.object.select_all(action="DESELECT")
        # Select all desired meshes at the same time
        for obj in selected_objects_original:
            obj.select_set(True)

    def _print_bpy(msg: Any, file: Optional[TextIO] = sys.stdout, *args, **kwargs):
        """
        Helper print function that also provides output inside the Blender console,
        in addition to the system console.
        """

        print(msg, file=file, *args, **kwargs)
        for window in bpy.context.window_manager.windows:
            for area in window.screen.areas:
                if area.type == "CONSOLE":
                    with bpy.context.temp_override(
                        window=window, screen=window.screen, area=area
                    ):
                        bpy.ops.console.scrollback_append(
                            text=str(msg),
                            type="ERROR" if file == sys.stderr else "OUTPUT",
                        )

    @classmethod
    def _process_meshes(
        cls,
        meshes_to_process: List,
        output_path: str,
        model_name: str,
        filetype_visual: Union[ExportFormat, str],
        filetype_collision: Union[ExportFormat, str],
        detail_level_visual: int,
        detail_level_collision: int,
        ignore_objects_visual: List[str],
        ignore_objects_collision: List[str],
    ) -> Dict[str, str]:
        """
        Process and export meshes of the model.
        """

        # Convert to Enum if strings were passed
        if isinstance(filetype_visual, str):
            filetype_visual = cls.ExportFormat.from_str(filetype_visual)
        if isinstance(filetype_collision, str):
            filetype_collision = cls.ExportFormat.from_str(filetype_collision)

        # Keep only object names that need processing in the ignore list
        meshes_to_process_names = [mesh.name for mesh in meshes_to_process]
        ignore_objects_visual = [
            name for name in ignore_objects_visual if name in meshes_to_process_names
        ]
        ignore_objects_collision = [
            name for name in ignore_objects_collision if name in meshes_to_process_names
        ]

        # Deselect all objects
        bpy.ops.object.select_all(action="DESELECT")
        # Select all desired meshes at the same time
        for obj in meshes_to_process:
            obj.select_set(True)

        return cls._export_geometry(
            output_path=output_path,
            model_name=model_name,
            filetype_visual=filetype_visual,
            filetype_collision=filetype_collision,
            detail_level_visual=detail_level_visual,
            detail_level_collision=detail_level_collision,
            ignore_objects_visual=ignore_objects_visual,
            ignore_objects_collision=ignore_objects_collision,
        )

    @classmethod
    def _export_geometry(
        cls,
        output_path: str,
        model_name: str,
        filetype_visual: ExportFormat,
        filetype_collision: ExportFormat,
        detail_level_visual: int,
        detail_level_collision: int,
        ignore_objects_visual: List[str],
        ignore_objects_collision: List[str],
    ) -> Dict[str, str]:
        """
        Export both visual and collision mesh geometry.
        """

        filepath_collision = cls._export_geometry_collision(
            output_path=output_path,
            model_name=model_name,
            filetype=filetype_collision,
            detail_level=detail_level_collision,
            ignore_object_names=ignore_objects_collision,
        )
        filepath_visual = cls._export_geometry_visual(
            output_path=output_path,
            model_name=model_name,
            filetype=filetype_visual,
            detail_level=detail_level_visual,
            ignore_object_names=ignore_objects_visual,
        )

        return {
            "filepath_mesh_collision": path.relpath(
                path=filepath_collision, start=output_path
            ),
            "filepath_mesh_visual": path.relpath(
                path=filepath_visual, start=output_path
            ),
        }

    @classmethod
    def _export_geometry_collision(
        cls,
        output_path: str,
        model_name: str,
        filetype: ExportFormat,
        detail_level: int,
        ignore_object_names: List[str],
    ) -> str:
        """
        Export collision geometry of the model with the specified `filetype`.
        Method `_pre_export_geometry_collision()` is called before the export.
        Method `_post_export_geometry_collision()` is called after the export.
        """

        # Hook call before export of collision geometry
        cls._pre_export_geometry_collision(
            detail_level=detail_level, ignore_object_names=ignore_object_names
        )

        resulting_output_path = filetype.export(
            path.join(output_path, cls.DIRNAME_MESHES_COLLISION, model_name)
        )

        # Hook call after export of collision geometry
        cls._post_export_geometry_collision(ignore_object_names=ignore_object_names)

        return resulting_output_path

    @classmethod
    def _export_geometry_visual(
        cls,
        output_path: str,
        model_name: str,
        filetype: ExportFormat,
        detail_level: int,
        ignore_object_names: List[str],
    ) -> str:
        """
        Export visual geometry of the model with the specified `filetype`.
        Method `_pre_export_geometry_visual()` is called before the export.
        Method `_post_export_geometry_visual()` is called after the export.
        """

        # Hook call before export of visual geometry
        cls._pre_export_geometry_visual(
            detail_level=detail_level,
            ignore_object_names=ignore_object_names,
        )

        resulting_output_path = filetype.export(
            path.join(output_path, cls.DIRNAME_MESHES_VISUAL, model_name)
        )

        # Hook call after export of visual geometry
        cls._post_export_geometry_collision(ignore_object_names=ignore_object_names)

        return resulting_output_path

    @classmethod
    def _sample_textures(
        cls, textures_dirpath: Optional[str]
    ) -> Dict[str, Optional[str]]:
        """
        Get PBR textures for the exported model from `textures_dirpath`. If the
        directory contains multiple texture sets, it is selected at random.
        """

        # Do not process if the texture directory is None
        if not textures_dirpath:
            return {}

        # Get the content of the texture directory
        textures = os.listdir(textures_dirpath)

        # Determine whether the directory contains multiple sets of textures
        choose_sample_random: bool = False
        for texture in textures:
            if path.isdir(path.join(textures_dirpath, texture)):
                choose_sample_random = True
                break

        if choose_sample_random:
            # Select a random set of PBR textures
            texture_dirpath = path.join(textures_dirpath, random.choice(textures))
        else:
            # The directory already points to a set of PBR textures
            texture_dirpath = textures_dirpath

        # Get the appropriate texture files
        texture_albedo: Optional[str] = None
        texture_roughness: Optional[str] = None
        texture_metalness: Optional[str] = None
        texture_normal: Optional[str] = None
        for texture in os.listdir(texture_dirpath):
            texture_cmp = cls._unify_string(texture)
            if not texture_albedo and (
                "color" in texture_cmp or "albedo" in texture_cmp
            ):
                texture_albedo = path.join(texture_dirpath, texture)
            elif not texture_roughness and "roughness" in texture_cmp:
                texture_roughness = path.join(texture_dirpath, texture)
            elif not texture_metalness and (
                "specular" in texture_cmp or "metalness" in texture_cmp
            ):
                texture_metalness = path.join(texture_dirpath, texture)
            elif not texture_normal and "normal" in texture_cmp:
                texture_normal = path.join(texture_dirpath, texture)
            else:
                cls._print_bpy(
                    f"Warn: File 'file://{path.join(texture_dirpath, texture)}' is "
                    "not a recognized texture type or there are multiple textures "
                    "of the same type inside 'file://{texture_dirpath}'.",
                    file=sys.stderr,
                )

        return {
            "texture_albedo": texture_albedo,
            "texture_roughness": texture_roughness,
            "texture_metalness": texture_metalness,
            "texture_normal": texture_normal,
        }

    @classmethod
    def _generate_sdf_file(
        cls,
        output_path: str,
        model_name: str,
        filepath_mesh_visual: str,
        filepath_mesh_collision: str,
        texture_albedo: Optional[str] = None,
        texture_roughness: Optional[str] = None,
        texture_metalness: Optional[str] = None,
        texture_normal: Optional[str] = None,
        material_texture_diffuse: Optional[
            Tuple[float, float, float]
        ] = MATERIAL_TEXTURE_DIFFUSE,
        material_texture_specular: Optional[
            Tuple[float, float, float]
        ] = MATERIAL_TEXTURE_SPECULAR,
        symlink_external_textures: bool = SYMLINK_EXTERNAL_TEXTURES,
        static: bool = STATIC,
        mass: Optional[float] = None,
        inertia: Optional[
            Tuple[
                Tuple[float, float, float],
                Tuple[float, float, float],
                Tuple[float, float, float],
            ]
        ] = None,
        centre_of_mass: Optional[Tuple[float, float, float]] = None,
        friction_coefficient: Optional[
            Union[float, Tuple[float, float]]
        ] = FRICTION_COEFFICIENT,
    ):
        """
        Generate SDF file from passed arguments and export to `output_path`.
        """

        # Initialize SDF with a single model and a link
        sdf = ElementTree.Element("sdf", attrib={"version": cls.SDF_VERSION})
        model = ElementTree.SubElement(sdf, "model", attrib={"name": model_name})
        statit_xml = ElementTree.SubElement(model, "static")
        statit_xml.text = str(static)
        link = ElementTree.SubElement(
            model, "link", attrib={"name": f"{model_name}_link"}
        )

        # Visual geometry
        visual = ElementTree.SubElement(
            link, "visual", attrib={"name": f"{model_name}_visual"}
        )
        visual_geometry = ElementTree.SubElement(visual, "geometry")
        visual_mesh = ElementTree.SubElement(visual_geometry, "mesh")
        visual_mesh_uri = ElementTree.SubElement(visual_mesh, "uri")
        visual_mesh_uri.text = filepath_mesh_visual
        # Material
        textures = (
            texture_albedo,
            texture_roughness,
            texture_metalness,
            texture_normal,
        )
        if any(texture for texture in textures):
            material = ElementTree.SubElement(visual, "material")
            pbr = ElementTree.SubElement(material, "pbr")
            metal = ElementTree.SubElement(pbr, "metal")

            texture_albedo, texture_roughness, texture_metalness, texture_normal = (
                cls._preprocess_texture_path(
                    texture,
                    output_path=output_path,
                    symlink_external_textures=symlink_external_textures,
                )
                for texture in textures
            )

            if texture_albedo:
                diffuse = ElementTree.SubElement(material, "diffuse")
                if material_texture_diffuse:
                    diffuse.text = " ".join(map(str, material_texture_diffuse))
                specular = ElementTree.SubElement(material, "specular")
                if material_texture_specular:
                    specular.text = " ".join(map(str, material_texture_specular))
                albedo_map = ElementTree.SubElement(metal, "albedo_map")
                albedo_map.text = texture_albedo
            if texture_roughness:
                roughness_map = ElementTree.SubElement(metal, "roughness_map")
                roughness_map.text = texture_roughness
            if texture_metalness:
                metalness_map = ElementTree.SubElement(metal, "metalness_map")
                metalness_map.text = texture_metalness
            if texture_normal:
                normal_map = ElementTree.SubElement(metal, "normal_map")
                normal_map.text = texture_normal

        # Collision geometry
        collision = ElementTree.SubElement(
            link, "collision", attrib={"name": f"{model_name}_collision"}
        )
        collision_geometry = ElementTree.SubElement(collision, "geometry")
        collision_mesh = ElementTree.SubElement(collision_geometry, "mesh")
        collision_mesh_uri = ElementTree.SubElement(collision_mesh, "uri")
        collision_mesh_uri.text = filepath_mesh_collision
        # Surface friction
        surface = ElementTree.SubElement(collision, "surface")
        surface_friction = ElementTree.SubElement(surface, "friction")
        ode_friction = ElementTree.SubElement(surface_friction, "ode")
        ode_friction_mu = ElementTree.SubElement(ode_friction, "mu")
        ode_friction_mu2 = ElementTree.SubElement(ode_friction, "mu2")
        if isinstance(friction_coefficient, Iterable):
            if len(friction_coefficient) == 2:
                # Randomize friction coefficient if a range is passed
                friction_coefficient = random.uniform(
                    friction_coefficient[0], friction_coefficient[1]
                )
            else:
                friction_coefficient = friction_coefficient[0]

        ode_friction_mu.text = ode_friction_mu2.text = str(friction_coefficient)
        bullet_friction = ElementTree.SubElement(surface_friction, "bullet")
        bullet_friction_coef = ElementTree.SubElement(bullet_friction, "friction")
        bullet_friction_coef2 = ElementTree.SubElement(bullet_friction, "friction2")
        bullet_friction_coef.text = bullet_friction_coef2.text = str(
            friction_coefficient
        )

        # Inertial
        if not static and (
            centre_of_mass is not None and mass is not None and inertia is not None
        ):
            inertial = ElementTree.SubElement(link, "inertial")
            pose = ElementTree.SubElement(inertial, "pose")
            pose.text = f"{' '.join(map(str, centre_of_mass))} 0.0 0.0 0.0"
            mass_xml = ElementTree.SubElement(inertial, "mass")
            mass_xml.text = str(mass)
            inertia_xml = ElementTree.SubElement(inertial, "inertia")
            inertia_xx = ElementTree.SubElement(inertia_xml, "ixx")
            inertia_xx.text = str(inertia[0][0])
            inertia_xy = ElementTree.SubElement(inertia_xml, "ixy")
            inertia_xy.text = str(inertia[0][1])
            inertia_xz = ElementTree.SubElement(inertia_xml, "ixz")
            inertia_xz.text = str(inertia[0][2])
            inertia_yy = ElementTree.SubElement(inertia_xml, "iyy")
            inertia_yy.text = str(inertia[1][1])
            inertia_yz = ElementTree.SubElement(inertia_xml, "iyz")
            inertia_yz.text = str(inertia[1][2])
            inertia_zz = ElementTree.SubElement(inertia_xml, "izz")
            inertia_zz.text = str(inertia[2][2])

        # Convert SDF to xml string and write to file
        sdf_xml_string = minidom.parseString(
            ElementTree.tostring(sdf, encoding="unicode")
        ).toprettyxml(indent="  ")
        sdf_file = open(path.join(output_path, cls.BASENAME_SDF), "w")
        sdf_file.write(sdf_xml_string)
        sdf_file.close()

    @classmethod
    def _generate_model_config_file(
        cls,
        output_path: str,
        model_name: str,
    ):
        """
        Generate model config for the SDF model.
        """

        # Initialize model config with its corresponding name
        model_config = ElementTree.Element("model")
        name = ElementTree.SubElement(model_config, "name")
        name.text = model_name

        # Version of the model (try to match version from the exported path)
        maybe_version = path.basename(output_path)
        if maybe_version.isnumeric():
            version = ElementTree.SubElement(model_config, "version")
            version.text = maybe_version

        # Path to SDF
        sdf_tag = ElementTree.SubElement(
            model_config, "sdf", attrib={"version": cls.SDF_VERSION}
        )
        sdf_tag.text = cls.BASENAME_SDF

        # Author name is based on ${USER}
        author = ElementTree.SubElement(model_config, "author")
        name = ElementTree.SubElement(author, "name")
        name.text = os.getlogin()
        # Keep track of Blender version that produced the model
        producer = ElementTree.SubElement(author, "producer")
        producer.text = f"Blender {bpy.app.version_string}"

        # Describe how the model was generated
        description = ElementTree.SubElement(model_config, "description")
        description.text = (
            f"Model generated from '{bpy.path.basename(bpy.data.filepath)}' by "
            f"'{path.relpath(path=__file__, start=bpy.data.filepath)}' Python script"
        )

        # Convert config to xml string and write to file
        model_config_xml_string = minidom.parseString(
            ElementTree.tostring(model_config, encoding="unicode")
        ).toprettyxml(indent="  ")
        model_config_file = open(
            path.join(output_path, cls.BASENAME_SDF_MODEL_CONFIG), "w"
        )
        model_config_file.write(model_config_xml_string)
        model_config_file.close()

    @classmethod
    def _generate_thumbnails(cls, output_path: str):
        """
        Render thumbnails for the SDF model.
        Currently, only a single viewport render is created using OpenGL.
        """

        # Create thumbnails directory for the model
        thumbnails_dir = path.join(output_path, cls.DIRNAME_THUMBNAILS)
        os.makedirs(name=thumbnails_dir, exist_ok=True)

        # Specify path for the thumbnail
        bpy.context.scene.render.filepath = path.join(thumbnails_dir, "0")

        # Set render parameters
        bpy.context.scene.render.resolution_x = 256
        bpy.context.scene.render.resolution_y = 256
        bpy.context.scene.render.pixel_aspect_x = 1.0
        bpy.context.scene.render.pixel_aspect_x = 1.0

        # Render image through viewport
        bpy.ops.render.opengl(write_still=True)

    @classmethod
    def _pre_export_geometry_collision(
        cls, detail_level: int, ignore_object_names: List[str] = []
    ):
        """
        A hook that is called before exporting collision geometry. Always chain up the
        parent implementation.
        By default, this hook handles reselecting objects from `ignore_object_names`.
        """

        cls._select_objects(names=ignore_object_names, type_filter="MESH", select=False)

    @classmethod
    def _post_export_geometry_collision(cls, ignore_object_names: List[str] = []):
        """
        A hook that is called after exporting collision geometry. Always chain up the
        parent implementation.
        By default, this hook handles deselecting objects from `ignore_object_names`.
        """

        cls._select_objects(names=ignore_object_names, type_filter="MESH", select=True)

    @classmethod
    def _pre_export_geometry_visual(
        cls,
        detail_level: int,
        ignore_object_names: List[str] = [],
    ):
        """
        A hook that is called before exporting visual geometry. Always chain up the
        parent implementation.
        By default, this hook handles reselecting objects from `ignore_object_names`.
        """

        cls._select_objects(names=ignore_object_names, type_filter="MESH", select=False)

    @classmethod
    def _post_export_geometry_visual(cls, ignore_object_names: List[str] = []):
        """
        A hook that is called after exporting visual geometry. Always chain up the
        parent implementation.
        By default, this hook handles deselecting objects from `ignore_object_names`.
        """

        cls._select_objects(names=ignore_object_names, type_filter="MESH", select=True)

    def _select_objects(
        names=List[str], type_filter: Optional[str] = None, select: bool = True
    ):
        """
        (De)select list of objects based on their `names`. List can be filtered
        according to the object type via `type_filter`.
        """

        for obj in bpy.context.selectable_objects:
            if type_filter and obj.type != type_filter:
                continue
            if obj.name in names:
                obj.select_set(select)

    def _unify_string(
        string: str,
        chars_to_remove: Union[str, Iterable[str]] = (
            " ",
            "_",
            "-",
            "(",
            ")",
            "[",
            "]",
            "{",
            "}",
        ),
        lowercase: bool = True,
    ) -> str:
        """
        Helper function unifies string for a more robust matching. The strings is
        changed to lower-case and `chars_to_remove` are removed.
        """

        string = string.strip()
        for char in chars_to_remove:
            string = string.replace(char, "")
        if lowercase:
            return string.lower()
        else:
            return string.upper()

    @classmethod
    def _preprocess_texture_path(
        cls,
        texture_original_filepath: Optional[str],
        output_path: str,
        symlink_external_textures: bool,
    ):
        """
        Preprocess filepath of a texture such that it is in the local model directory
        path. If `symlink_external_textures` is enabled, symbolic links will be
        created. No copy or symlink will be made if the `texture_original_filepath` is
        already a subpath of `output_path`.
        This can fail due to the lack of filesystem permissions.
        """

        # Skip processing of unset textures
        if not texture_original_filepath:
            return None

        # Make sure the texture is valid
        if not path.exists(texture_original_filepath):
            raise ValueError(
                f"Texture 'file://{texture_original_filepath}' does not exist!"
            )

        # Copy over the texture inside the model directory, or create a symbolic link
        # Only do this if the texture is not already under the export directory
        if texture_original_filepath.startswith(output_path):
            texture_target_filepath = texture_original_filepath
        else:
            texture_dir = path.join(output_path, cls.DIRNAME_TEXTURES)
            texture_target_filepath = path.join(
                texture_dir, path.basename(texture_original_filepath)
            )
            os.makedirs(name=texture_dir, exist_ok=True)
            if symlink_external_textures:
                try:
                    os.symlink(
                        src=texture_original_filepath, dst=texture_target_filepath
                    )
                except OSError as err:
                    import errno

                    if err.errno == errno.EEXIST:
                        os.remove(texture_target_filepath)
                        os.symlink(
                            src=texture_original_filepath, dst=texture_target_filepath
                        )
                    else:
                        raise err
            else:
                shutil.copy(src=texture_original_filepath, dst=texture_target_filepath)

        return path.relpath(path=texture_target_filepath, start=output_path)

    @classmethod
    def _try_get_versioned_model_path(
        cls, output_dir: str, model_name: str, model_version: Optional[int]
    ) -> str:
        """
        Return versioned model directory path if `model_version` is specified. For
        negative `model_version` and an existing model directory, the next version will
        be used to avoid overwriting.
        """

        unversioned_model_path = path.join(output_dir, model_name)

        if model_version is None:
            return unversioned_model_path
        elif model_version < 0:
            return path.join(
                unversioned_model_path,
                str(cls._get_next_model_version(model_path=unversioned_model_path)),
            )
        else:
            return path.join(unversioned_model_path, model_version)

    def _get_next_model_version(model_path: str) -> int:
        """
        Return the next version if model already exists. Otherwise, return '1' as the
        initial (first) version.
        """

        if path.exists(model_path):
            last_version = max(
                [
                    int(path.basename(subdir))
                    for subdir in os.scandir(model_path)
                    if subdir.is_dir() and path.basename(subdir).isnumeric()
                ]
            )
            return last_version + 1
        else:
            return 1
