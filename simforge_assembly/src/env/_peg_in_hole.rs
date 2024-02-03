use std::{ops::Deref, pin::Pin};

use ::pxr::pxr::UsdTimeCode;
use autocxx::WithinBox;
use gymnasium::sys as gymnasium;
use omniverse::{omni, pxr, ToCppString};
use pxr::{TfToken, VtValue};
use pyo3::IntoPy;
use rand::seq::SliceRandom;

/// Control of velocity in Cartesian space
/// - transX, transY, transZ, rotX, rotY, rotZ
pub type ActionSpace = [f32; 6];

/// Relative pose of the bottom of the peg with respect to the hole entrance (oriented with the flat surface of he module)
/// - ent_rel_posX, ent_rel_posY, ent_rel_posZ, ent_rel_rotXX, ent_rel_rotXX, ent_rel_rotZX, ent_rel_rotXY, ent_rel_rotXY, ent_rel_rotZY
/// Relative pose of the bottom of the peg with respect to the hole bottom (oriented with the hole)
/// - bot_rel_posX, bot_rel_posY, bot_rel_posZ, bot_rel_rotXX, bot_rel_rotXX, bot_rel_rotZX, bot_rel_rotXY, bot_rel_rotXY, bot_rel_rotZY
pub type ObservationSpace = [f32; 18];

/// Reward
pub type RewardType = f32;

/// Termination
/// Success:
/// - The bottom of the peg touches the bottom of the hole
/// Failure:
/// - The bottom of the peg is below the top of the module && outside of module XY boundaries + extra tolerance
pub type TerminationType = bool;

/// Truncation
/// Episode steps:
/// - Episode is longer than ~10 seconds
pub type TruncationType = bool;

const EPISODE_STEP_LIMIT: usize = 2000;

pub struct PegInHoleEnv {
    pub app: isaac_sim::SimulationApp,
    pub stage: Pin<Box<pxr::UsdStageWeakPtr>>,
    pub timeline: Pin<Box<omni::timeline::Timeline>>,
    pub mesh_filepaths: Vec<std::path::PathBuf>,
    pub n_envs: usize,
    pub joints: Vec<Pin<Box<pxr::UsdPrim>>>,
    pub observation_space: pyo3::Py<gymnasium::Space>,
    pub action_space: pyo3::Py<gymnasium::Space>,
    pub peg_translate_op: Option<Pin<Box<pxr::UsdGeomXformOp>>>,
    pub peg_rotate_op: Option<Pin<Box<pxr::UsdGeomXformOp>>>,
    pub initial_peg_to_bottom_distance: f32,
    pub previous_peg_to_bottom_transform: Option<nalgebra::IsometryMatrix3<f32>>,
    pub step_counter: usize,
}

unsafe impl Send for PegInHoleEnv {}

impl PegInHoleEnv {
    pub fn new(mesh_dir: std::path::PathBuf, n_envs: usize, render: bool) -> Self {
        // Launch the simulation app
        let launch_config = omni::kit::AppDesc::builder()
            .experience(std::path::Path::new(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/apps/omni.isaac.sim.rust.kit"
            )))
            .kit_args(
                omni::kit::AppDesc::kit_args_builder()
                    .headless(!render)
                    .ext_folder(isaac_sim::isaac_sim_path().join("apps"))
                    .ext_folder(isaac_sim::isaac_sim_path().join("exts"))
                    .ext_folder(isaac_sim::isaac_sim_path().join("extscache"))
                    .ext_folder(isaac_sim::isaac_sim_path().join("extsPhysics"))
                    .build(),
            )
            .build()
            .unwrap();
        let app = isaac_sim::SimulationApp::new(&launch_config).unwrap();
        let mut context = std::mem::ManuallyDrop::new(unsafe {
            Box::into_pin(Box::from_raw(omni::usd::UsdManager::createContext(
                &"".into_cpp(),
            )))
        });

        // Create timeline
        let timeline = context.getTimeline();
        let timeline: Pin<Box<omni::timeline::Timeline>> = unsafe {
            Box::into_pin(Box::from_raw(
                timeline.as_ref().unwrap() as *const _ as *mut _
            ))
        };

        // Create a new stage if there is none yet
        let mut stage = if pxr::UsdUtilsStageCache::Get1().IsEmpty() {
            let is_success = context.as_mut().newStage1();
            assert!(is_success);

            // Create World Xform
            let mut stage = context.as_mut().getStage().within_box();
            let path_module = pxr::SdfPath::new1(&"/World".into_cpp()).within_box();
            let type_name = pxr::TfToken::new3(&"Xform".into_cpp()).within_box();
            let prim = stage
                .as_deref_mut()
                .DefinePrim(&path_module, &type_name)
                .within_box();
            stage.as_deref_mut().SetDefaultPrim(&prim);
            stage
        } else {
            context.as_mut().getStage().within_box()
        };

        // Define physics scene
        let default_prim = stage.as_mut().GetDefaultPrim().within_box();
        let physics_scene_path = default_prim
            .GetPath()
            .within_box()
            .AppendPath(&pxr::SdfPath::new1(&"physics".into_cpp()).within_box())
            .within_box()
            .AppendPath(&pxr::SdfPath::new1(&"scene".into_cpp()).within_box())
            .within_box();
        let physics_scene =
            pxr::UsdPhysicsScene::Define(AsRef::as_ref(&stage), &physics_scene_path).within_box();

        // Disable gravity
        let attr = physics_scene
            .CreateGravityMagnitudeAttr(&VtValue::from(0.0_f32), false)
            .within_box();
        attr.Set1(
            &VtValue::from(0.0_f32),
            pxr::UsdTimeCode::Default().within_box(),
        );
        let is_success = stage
            .GetPrimAtPath(&physics_scene_path)
            .within_box()
            .ApplyAPI(pxr::TfType::FindByName(
                &"PhysxSchemaPhysxSceneAPI".into_cpp(),
            ));
        assert!(is_success);

        // Set time step
        stage
            .GetPrimAtPath(&physics_scene_path)
            .within_box()
            .as_mut()
            .GetAttribute(&TfToken::new3(&"physxScene:timeStepsPerSecond".into_cpp()).within_box())
            .within_box()
            .Set1(
                &VtValue::from(100_u32),
                pxr::UsdTimeCode::Default().within_box(),
            );

        let mesh_filepaths: Vec<_> = std::fs::read_dir(mesh_dir)
            .unwrap()
            .map(|res| res.map(|e| e.path()).unwrap())
            .collect();

        let (observation_space, action_space) = pyo3::Python::with_gil(|py| {
            let none = py.None();
            let low = (-1.0_f32).into_py(py);
            let high = (1.0_f32).into_py(py);
            let t_f32 = py.import("numpy").unwrap().getattr("float32").unwrap();
            let observation_space = gymnasium::spaces::Box::new(
                py,
                low.as_ref(py),
                high.as_ref(py),
                Some(vec![18]),
                t_f32,
                none.as_ref(py),
            )
            .unwrap()
            .extract()
            .unwrap();
            let action_space = gymnasium::spaces::Box::new(
                py,
                low.as_ref(py),
                high.as_ref(py),
                Some(vec![6]),
                t_f32,
                none.as_ref(py),
            )
            .unwrap()
            .extract()
            .unwrap();

            (observation_space, action_space)
        });

        let mut env = Self {
            app,
            stage,
            timeline,
            mesh_filepaths,
            n_envs,
            joints: vec![],
            observation_space,
            action_space,
            peg_translate_op: None,
            peg_rotate_op: None,
            previous_peg_to_bottom_transform: None,
            initial_peg_to_bottom_distance: 0.0,
            step_counter: 0,
        };

        env.joints = env.create_envs();

        env
    }

    pub fn create_envs(&mut self) -> Vec<Pin<Box<pxr::UsdPrim>>> {
        (0..self.n_envs)
            .map(|i| {
                let ((path_module, prim_module), (_path_hole, prim_hole), (path_peg, prim_peg)) =
                    self.define_prims(i);

                Self::add_mesh_references(&self.mesh_filepaths, &prim_hole, &prim_peg);

                self.transform_module(&prim_module, i);
                self.transform_peg_random(&prim_peg);

                Self::apply_api_hole(&prim_hole);
                Self::apply_api_peg(&prim_peg);

                self.filter_collisions(&path_module, i);

                self.create_joint(&path_module, &path_peg)
            })
            .collect()
    }

    pub fn start_timeline(&mut self) {
        let start_time = self.timeline.timeToTimeCode(0.0);
        let end_time = self.timeline.timeToTimeCode(100000.0);
        self.timeline.as_mut().play(start_time, end_time, false);
    }

    pub fn reset(&mut self) -> (ObservationSpace, std::collections::HashMap<String, String>) {
        self.initial_peg_to_bottom_distance = 0.0;
        self.previous_peg_to_bottom_transform = None;
        self.step_counter = 0;

        let default_prim = self.stage.as_mut().GetDefaultPrim().within_box();
        let path_module = default_prim
            .GetPath()
            .within_box()
            .AppendPath(
                &pxr::SdfPath::new1(&format!("module_peg_in_hole_0").into_cpp()).within_box(),
            )
            .within_box();

        // Get transform of peg
        let path_peg = path_module
            .AppendPath(&pxr::SdfPath::new1(&"peg".into_cpp()).within_box())
            .within_box();
        let prim_peg = self.stage.GetPrimAtPath(&path_peg).within_box();

        self.transform_peg_random(&prim_peg);
        self.update();

        let (transform_peg_to_hole_entrance, transform_peg_to_hole_bottom) = self.get_transforms();
        let obs = self.get_obs(transform_peg_to_hole_entrance, transform_peg_to_hole_bottom);

        (obs, std::collections::HashMap::new())
    }

    pub fn step(
        &mut self,
        action: ActionSpace,
    ) -> (
        ObservationSpace,
        f32,
        bool,
        bool,
        std::collections::HashMap<String, String>,
    ) {
        let i = 0;

        ["transX", "transY", "transZ", "rotX", "rotY", "rotZ"]
            .iter()
            .zip(action)
            .for_each(|(axis, mut action)| {
                if axis.starts_with("trans") {
                    action *= 1.0;
                } else if axis.starts_with("rot") {
                    action *= 90.0;
                } else {
                    unreachable!();
                }

                let drive = pxr::UsdPhysicsDriveAPI::Get1(
                    &self.joints[i],
                    &pxr::TfToken::new3(&axis.into_cpp()).within_box(),
                )
                .within_box();

                drive.GetTargetVelocityAttr().within_box().Set1(
                    &pxr::VtValue::from(action),
                    pxr::UsdTimeCode::Default().within_box(),
                );
            });

        self.app.update();

        let (transform_peg_to_hole_entrance, transform_peg_to_hole_bottom) = self.get_transforms();

        let obs = self.get_obs(transform_peg_to_hole_entrance, transform_peg_to_hole_bottom);
        let rew = self.get_reward(transform_peg_to_hole_bottom);
        let (terminated, mut truncated, terminal_reward) =
            self.is_done(transform_peg_to_hole_entrance, transform_peg_to_hole_bottom);

        self.step_counter += 1;
        if self.step_counter > EPISODE_STEP_LIMIT {
            truncated = true;
        }

        (
            obs,
            rew + terminal_reward,
            terminated,
            truncated,
            std::collections::HashMap::new(),
        )
    }

    pub fn get_obs(
        &mut self,
        transform_peg_to_hole_entrance: nalgebra::IsometryMatrix3<f32>,
        transform_peg_to_hole_bottom: nalgebra::IsometryMatrix3<f32>,
    ) -> ObservationSpace {
        let rotation6d_peg_to_hole_entrance = transform_peg_to_hole_entrance
            .rotation
            .matrix()
            .fixed_view::<3, 2>(0, 0);
        let rotation6d_peg_to_hole_bottom = transform_peg_to_hole_bottom
            .rotation
            .matrix()
            .fixed_view::<3, 2>(0, 0);

        [
            transform_peg_to_hole_entrance.translation.vector.x,
            transform_peg_to_hole_entrance.translation.vector.y,
            transform_peg_to_hole_entrance.translation.vector.z,
            rotation6d_peg_to_hole_entrance[0],
            rotation6d_peg_to_hole_entrance[1],
            rotation6d_peg_to_hole_entrance[2],
            rotation6d_peg_to_hole_entrance[3],
            rotation6d_peg_to_hole_entrance[4],
            rotation6d_peg_to_hole_entrance[5],
            transform_peg_to_hole_bottom.translation.vector.x,
            transform_peg_to_hole_bottom.translation.vector.y,
            transform_peg_to_hole_bottom.translation.vector.z,
            rotation6d_peg_to_hole_bottom[0],
            rotation6d_peg_to_hole_bottom[1],
            rotation6d_peg_to_hole_bottom[2],
            rotation6d_peg_to_hole_bottom[3],
            rotation6d_peg_to_hole_bottom[4],
            rotation6d_peg_to_hole_bottom[5],
        ]
    }

    pub fn get_reward(
        &mut self,
        transform_peg_to_hole_bottom: nalgebra::IsometryMatrix3<f32>,
    ) -> RewardType {
        let identity = nalgebra::IsometryMatrix3::<f32>::identity();

        if self.previous_peg_to_bottom_transform.is_none() {
            self.previous_peg_to_bottom_transform = Some(transform_peg_to_hole_bottom);
            self.initial_peg_to_bottom_distance = (transform_peg_to_hole_bottom
                .to_matrix()
                .fixed_view::<3, 4>(0, 0)
                - identity.to_matrix().fixed_view::<3, 4>(0, 0))
            .norm();
            0.0
        } else {
            // let previous_transform = self.previous_peg_to_bottom_transform.as_ref().unwrap();

            // let previous_distance = (previous_transform.to_matrix().fixed_view::<3, 4>(0, 0)
            //     - identity.to_matrix().fixed_view::<3, 4>(0, 0))
            // .norm();

            let current_distance = (transform_peg_to_hole_bottom
                .to_matrix()
                .fixed_view::<3, 4>(0, 0)
                - identity.to_matrix().fixed_view::<3, 4>(0, 0))
            .norm();

            if current_distance > self.initial_peg_to_bottom_distance {
                0.0
            } else {
                // Reward between 0 and 1 (1 if closer)
                1.0 - (current_distance / self.initial_peg_to_bottom_distance)
            }
        }
    }

    pub fn is_done(
        &mut self,
        transform_peg_to_hole_entrance: nalgebra::IsometryMatrix3<f32>,
        transform_peg_to_hole_bottom: nalgebra::IsometryMatrix3<f32>,
    ) -> (bool, bool, f32) {
        let terminated;
        let reward;

        // Terminate as success if the distance between the bottom of the peg and the bottom of the hole is below a threshold
        let identity = nalgebra::IsometryMatrix3::<f32>::identity();
        let distance = (transform_peg_to_hole_bottom
            .to_matrix()
            .fixed_view::<3, 4>(0, 0)
            - identity.to_matrix().fixed_view::<3, 4>(0, 0))
        .norm();
        if distance < 0.05 {
            // println!("Success!");
            terminated = true;
            reward = 1.0;
        } else {
            let offset = transform_peg_to_hole_entrance.translation.vector;

            // Terminate if the positional offset is too large (too far away from the hole entrance)
            if offset.x.abs() > 0.5 || offset.y.abs() > 0.5 || offset.z > 0.5 {
                // println!("Failure (outside)!");
                terminated = true;
                reward = 0.0;
            }
            // Terminate if the peg is boing below the module
            else if offset.z < -0.05 && (offset.x.abs() > 0.1 || offset.y.abs() > 0.1) {
                // println!("Failure (below)!");
                terminated = true;
                reward = 0.0;
            } else {
                terminated = false;
                reward = 0.0;
            }
        }

        (terminated, false, reward)
    }

    fn get_transforms(
        &mut self,
    ) -> (
        nalgebra::IsometryMatrix3<f32>,
        nalgebra::IsometryMatrix3<f32>,
    ) {
        let default_prim = self.stage.as_mut().GetDefaultPrim().within_box();
        let path_module = default_prim
            .GetPath()
            .within_box()
            .AppendPath(
                &pxr::SdfPath::new1(&format!("module_peg_in_hole_0").into_cpp()).within_box(),
            )
            .within_box();

        // Get transform of hole entrance and bottom
        let path_hole = path_module
            .AppendPath(&pxr::SdfPath::new1(&"hole".into_cpp()).within_box())
            .within_box();
        let path_hole_entrance = path_hole
            .AppendPath(&pxr::SdfPath::new1(&"entrance".into_cpp()).within_box())
            .within_box();
        let path_hole_bottom = path_hole
            .AppendPath(&pxr::SdfPath::new1(&"bottom".into_cpp()).within_box())
            .within_box();
        let prim_hole_entrance = self.stage.GetPrimAtPath(&path_hole_entrance).within_box();
        let xform_hole_entrance = pxr::UsdGeomXformable::new(&prim_hole_entrance).within_box();
        let transform_hole_entrance = Self::get_transform(&xform_hole_entrance);
        let prim_hole_bottom = self.stage.GetPrimAtPath(&path_hole_bottom).within_box();
        let xform_hole_bottom = pxr::UsdGeomXformable::new(&prim_hole_bottom).within_box();
        let transform_hole_bottom = Self::get_transform(&xform_hole_bottom);

        // Get transform of peg
        let path_peg = path_module
            .AppendPath(&pxr::SdfPath::new1(&"peg".into_cpp()).within_box())
            .within_box();
        let prim_peg = self.stage.GetPrimAtPath(&path_peg).within_box();
        let xform_peg = pxr::UsdGeomXformable::new(&prim_peg).within_box();
        let transform_peg = Self::get_transform(&xform_peg);

        let transform_peg_to_hole_entrance = transform_hole_entrance.inv_mul(&transform_peg);
        let transform_peg_to_hole_bottom = transform_hole_bottom.inv_mul(&transform_peg);

        (transform_peg_to_hole_entrance, transform_peg_to_hole_bottom)
    }

    fn get_transform(xformable: &pxr::UsdGeomXformable) -> nalgebra::IsometryMatrix3<f32> {
        let mut transform = pxr::GfMatrix4d::new().within_box();
        let mut resetsxformstack = false;
        let is_success = unsafe {
            xformable.GetLocalTransformation(
                std::mem::transmute(transform.as_mut()),
                &mut resetsxformstack,
                UsdTimeCode::Default().within_box(),
            )
        };
        assert!(is_success);
        let matrix = unsafe { std::slice::from_raw_parts(transform.data1(), 16) };
        let matrix = nalgebra::Matrix4::from_column_slice(matrix);
        nalgebra::IsometryMatrix3::from_parts(
            nalgebra::Translation3::from(matrix.column(3).xyz()),
            nalgebra::Rotation3::from_matrix_unchecked(
                matrix.fixed_view::<3, 3>(0, 0).into_owned(),
            ),
        )
        .cast()
    }

    pub fn is_running(&mut self) -> bool {
        self.app.is_running()
    }

    pub fn is_playing(&mut self) -> bool {
        self.timeline.isPlaying()
    }

    pub fn update(&mut self) {
        self.app.update();
    }

    pub fn define_prims(
        &mut self,
        i: usize,
    ) -> (
        (Pin<Box<pxr::SdfPath>>, Pin<Box<pxr::UsdPrim>>),
        (Pin<Box<pxr::SdfPath>>, Pin<Box<pxr::UsdPrim>>),
        (Pin<Box<pxr::SdfPath>>, Pin<Box<pxr::UsdPrim>>),
    ) {
        let default_prim = self.stage.as_mut().GetDefaultPrim().within_box();
        // Define module
        let path_module = default_prim
            .GetPath()
            .within_box()
            .AppendPath(
                &pxr::SdfPath::new1(&format!("module_peg_in_hole_{i}").into_cpp()).within_box(),
            )
            .within_box();
        let type_name = pxr::TfToken::new3(&"Xform".into_cpp()).within_box();
        let prim_module = self
            .stage
            .as_deref_mut()
            .DefinePrim(&path_module, &type_name)
            .within_box();

        // Define hole
        let path_hole = path_module
            .AppendPath(&pxr::SdfPath::new1(&"hole".into_cpp()).within_box())
            .within_box();
        let prim_hole = self
            .stage
            .as_deref_mut()
            .DefinePrim(&path_hole, &type_name)
            .within_box();

        // Define peg
        let path_peg = path_module
            .AppendPath(&pxr::SdfPath::new1(&"peg".into_cpp()).within_box())
            .within_box();
        let prim_peg = self
            .stage
            .as_deref_mut()
            .DefinePrim(&path_peg, &type_name)
            .within_box();

        (
            (path_module, prim_module),
            (path_hole, prim_hole),
            (path_peg, prim_peg),
        )
    }

    pub fn add_mesh_references(
        mesh_filepaths: &[std::path::PathBuf],
        prim_hole: &pxr::UsdPrim,
        prim_peg: &pxr::UsdPrim,
    ) {
        // Select a random mesh
        let mesh_path = mesh_filepaths.choose(&mut rand::thread_rng()).unwrap();

        // Create and add a (mesh) reference for the hole
        let reference_hole = pxr::SdfReference::new(
            &mesh_path.to_string_lossy().into_cpp(),
            &pxr::SdfPath::new1(&"/module/hole".into_cpp()).within_box(),
            &pxr::SdfLayerOffset::new(0.0, 1.0).within_box(),
            &pxr::VtDictionary::new(),
        )
        .within_box();
        prim_hole
            .GetReferences()
            .within_box()
            .as_mut()
            .AddReference(
                &reference_hole,
                pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
            );
        let _prim_hole_mesh = prim_hole
            .GetChild(&pxr::TfToken::new3(&"hole_mesh".into_cpp()).within_box())
            .within_box();

        // Create and add a (mesh) reference for the peg
        let reference_peg = pxr::SdfReference::new(
            &mesh_path.to_string_lossy().into_cpp(),
            &pxr::SdfPath::new1(&"/module/peg".into_cpp()).within_box(),
            &pxr::SdfLayerOffset::new(0.0, 1.0).within_box(),
            &pxr::VtDictionary::new(),
        )
        .within_box();
        prim_peg.GetReferences().within_box().as_mut().AddReference(
            &reference_peg,
            pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
        );
        let _prim_peg_mesh = prim_peg
            .GetChild(&pxr::TfToken::new3(&"peg_mesh".into_cpp()).within_box())
            .within_box();
    }

    pub fn filter_collisions(&self, path_module: &pxr::SdfPath, i: usize) {
        let default_prim = self.stage.GetDefaultPrim().within_box();

        let cgroup_path = default_prim
            .GetPath()
            .within_box()
            .AppendPath(&pxr::SdfPath::new1(&"physics".into_cpp()).within_box())
            .within_box()
            .AppendPath(&pxr::SdfPath::new1(&"collision_groups".into_cpp()).within_box())
            .within_box()
            .AppendPath(&pxr::SdfPath::new1(&format!("group_{i}").into_cpp()).within_box())
            .within_box();
        let collision_group =
            pxr::UsdPhysicsCollisionGroup::Define(AsRef::as_ref(&self.stage), &cgroup_path)
                .within_box();
        // Include the module
        let mut colliders: std::pin::Pin<Box<pxr::UsdCollectionAPI>> =
            collision_group.GetCollidersCollectionAPI().within_box();
        let mut includes_rel = colliders.as_mut().CreateIncludesRel().within_box();
        includes_rel.as_mut().AddTarget(
            path_module,
            pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
        );
        let mut filtered_rel = collision_group.CreateFilteredGroupsRel().within_box();
        // Filter collisions with all other modules
        for j in 0..self.n_envs {
            if i == j {
                continue;
            }

            let cgroup_path = default_prim
                .GetPath()
                .within_box()
                .AppendPath(&pxr::SdfPath::new1(&"physics".into_cpp()).within_box())
                .within_box()
                .AppendPath(&pxr::SdfPath::new1(&"collision_groups".into_cpp()).within_box())
                .within_box()
                .AppendPath(&pxr::SdfPath::new1(&format!("group_{j}").into_cpp()).within_box())
                .within_box();

            filtered_rel.as_mut().AddTarget(
                &cgroup_path,
                pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
            );
        }
    }

    pub fn transform_module(&self, prim_module: &pxr::UsdPrim, i: usize) {
        // Transform the peg-in-hole module into its position within a grid (similar to what cloner does)
        let empty_tftoken = pxr::TfToken::new().within_box();
        let prim_xform = pxr::UsdGeomXformable::new(prim_module).within_box();
        let mut translation = prim_xform
            .AddTranslateOp(
                pxr::UsdGeomXformOp_Precision::PrecisionFloat,
                &empty_tftoken,
                false,
            )
            .within_box();
        let new_pos = pxr::GfVec3f::new2(
            (i % (self.n_envs as f32).sqrt() as usize) as f32 * 0.25,
            (i / (self.n_envs as f32).sqrt() as usize) as f32 * 0.25,
            0.0,
        )
        .within_box();
        let res = translation.as_mut().set_vec3f(&new_pos);
        assert!(res);
    }

    pub fn transform_peg_random(&mut self, prim_peg: &pxr::UsdPrim) {
        // Transform peg above the hole
        let empty_tftoken = pxr::TfToken::new().within_box();
        let peg_xform = pxr::UsdGeomXformable::new(prim_peg).within_box();
        if self.peg_translate_op.is_none() {
            self.peg_translate_op = Some(
                peg_xform
                    .AddTranslateOp(
                        pxr::UsdGeomXformOp_Precision::PrecisionFloat,
                        &empty_tftoken,
                        false,
                    )
                    .within_box(),
            );
        }
        let new_pos = pxr::GfVec3f::new2(
            2.0 * (rand::random::<f32>() - 0.5) * 0.25,
            2.0 * (rand::random::<f32>() - 0.5) * 0.25,
            (rand::random::<f32>() + 0.25) * 0.4,
        )
        .within_box();
        let res = self
            .peg_translate_op
            .as_mut()
            .unwrap()
            .as_mut()
            .set_vec3f(&new_pos);
        assert!(res);

        if self.peg_rotate_op.is_none() {
            self.peg_rotate_op = Some(
                peg_xform
                    .AddOrientOp(
                        pxr::UsdGeomXformOp_Precision::PrecisionFloat,
                        &empty_tftoken,
                        false,
                    )
                    .within_box(),
            );
        }
        let new_rot = pxr::GfQuatf::new2(
            2.0 * (rand::random::<f32>() - 0.5),
            2.0 * (rand::random::<f32>() - 0.5),
            2.0 * (rand::random::<f32>() - 0.5),
            2.0 * (rand::random::<f32>() - 0.5),
        )
        .within_box();
        let res = self
            .peg_rotate_op
            .as_mut()
            .unwrap()
            .as_mut()
            .set_quatf(&new_rot);
        assert!(res);
    }

    pub fn apply_api_hole(prim_hole: &pxr::UsdPrim) {
        // Add collision APIs for hole
        let _hole_collision_api = pxr::UsdPhysicsCollisionAPI::Apply(prim_hole).within_box();
    }

    pub fn apply_api_peg(prim_peg: &pxr::UsdPrim) {
        // Add collision APIs for peg
        let _peg_collision_api = pxr::UsdPhysicsCollisionAPI::Apply(prim_peg).within_box();
        let mut peg_mesh_collision_api =
            pxr::UsdPhysicsMeshCollisionAPI::Apply(prim_peg).within_box();
        // Set and configure SDF collider approximator
        peg_mesh_collision_api
            .as_mut()
            .CreateApproximationAttr(
                &VtValue::from(TfToken::new3(&"sdf".into_cpp()).within_box().deref()),
                false,
            )
            .within_box()
            .Set1(
                &VtValue::from(TfToken::new3(&"sdf".into_cpp()).within_box().deref()),
                pxr::UsdTimeCode::Default().within_box(),
            );
        let is_success = prim_peg.ApplyAPI(pxr::TfType::FindByName(
            &"PhysxSchemaPhysxSDFMeshCollisionAPI".into_cpp(),
        ));
        assert!(is_success);
        prim_peg
            .GetAttribute(
                &TfToken::new3(&"physxSDFMeshCollision:sdfResolution".into_cpp()).within_box(),
            )
            .within_box()
            .Set1(
                &VtValue::from(32_i32),
                pxr::UsdTimeCode::Default().within_box(),
            );

        // Add rigid body APIs for the peg
        let _peg_rigid_body_api = pxr::UsdPhysicsRigidBodyAPI::Apply(prim_peg).within_box();
        let is_success = prim_peg.ApplyAPI(pxr::TfType::FindByName(
            &"PhysxSchemaPhysxRigidBodyAPI".into_cpp(),
        ));
        assert!(is_success);

        // Disable all damping and sleep/stabilization for the peg
        prim_peg
            .GetAttribute(&TfToken::new3(&"physxRigidBody:linearDamping".into_cpp()).within_box())
            .within_box()
            .Set1(
                &VtValue::from(0.0_f32),
                pxr::UsdTimeCode::Default().within_box(),
            );
        prim_peg
            .GetAttribute(&TfToken::new3(&"physxRigidBody:angularDamping".into_cpp()).within_box())
            .within_box()
            .Set1(
                &VtValue::from(0.0_f32),
                pxr::UsdTimeCode::Default().within_box(),
            );
        prim_peg
            .GetAttribute(&TfToken::new3(&"physxRigidBody:sleepThreshold".into_cpp()).within_box())
            .within_box()
            .Set1(
                &VtValue::from(0.0_f32),
                pxr::UsdTimeCode::Default().within_box(),
            );
        prim_peg
            .GetAttribute(
                &TfToken::new3(&"physxRigidBody:stabilizationThreshold".into_cpp()).within_box(),
            )
            .within_box()
            .Set1(
                &VtValue::from(0.0_f32),
                pxr::UsdTimeCode::Default().within_box(),
            );

        // Add mass APIs for peg
        let _peg_mass_api = pxr::UsdPhysicsMassAPI::Apply(prim_peg).within_box();
    }

    pub fn create_joint(
        &mut self,
        path_module: &pxr::SdfPath,
        path_peg: &pxr::SdfPath,
    ) -> Pin<Box<pxr::UsdPrim>> {
        // Create a 6D joint from the module to the peg (to control the motion of the peg)
        let path_joint = path_peg
            .AppendPath(&pxr::SdfPath::new1(&"joint".into_cpp()).within_box())
            .within_box();
        let mut joint =
            pxr::UsdPhysicsJoint::Define(AsRef::as_ref(&self.stage), &path_joint).within_box();
        joint.as_mut().CreateBody0Rel().within_box().AddTarget(
            path_module,
            pxr::UsdListPosition::UsdListPositionFrontOfPrependList,
        );
        joint.as_mut().CreateBody1Rel().within_box().AddTarget(
            path_peg,
            pxr::UsdListPosition::UsdListPositionFrontOfPrependList,
        );
        // Enable collisions between the peg and the module (joint has collisions disabled by default)
        joint
            .CreateCollisionEnabledAttr(&VtValue::from(true), false)
            .within_box()
            .Set1(
                &VtValue::from(true),
                pxr::UsdTimeCode::Default().within_box(),
            );

        let joint_prim = self.stage.GetPrimAtPath(&path_joint).within_box();

        // Add drive APIs for the joint
        ["transX", "transY", "transZ", "rotX", "rotY", "rotZ"]
            .iter()
            .for_each(|axis| {
                let drive = pxr::UsdPhysicsDriveAPI::Apply(
                    &joint_prim,
                    &pxr::TfToken::new3(&axis.into_cpp()).within_box(),
                )
                .within_box();

                // Set the type of the drive
                let drive_type = "acceleration"; // "effort"
                drive
                    .CreateTypeAttr(
                        &pxr::VtValue::from(
                            pxr::TfToken::new3(&drive_type.into_cpp())
                                .within_box()
                                .deref(),
                        ),
                        false,
                    )
                    .within_box()
                    .Set1(
                        &pxr::VtValue::from(
                            pxr::TfToken::new3(&drive_type.into_cpp())
                                .within_box()
                                .deref(),
                        ),
                        pxr::UsdTimeCode::Default().within_box(),
                    );

                // Set the damping of the drive
                let damping = pxr::VtValue::from(1.0_f32);
                drive
                    .CreateDampingAttr(&damping, false)
                    .within_box()
                    .Set1(&damping, pxr::UsdTimeCode::Default().within_box());

                // Create target velocity interface
                drive
                    .CreateTargetVelocityAttr(&pxr::VtValue::from(0.0_f32), false)
                    .within_box();
            });

        joint_prim
    }
}
