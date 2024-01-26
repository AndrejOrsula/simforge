use std::{ops::Deref, pin::Pin};

use autocxx::WithinBox;
use itertools::Itertools;
use omniverse::{omni, pxr, ToCppString};
use pxr::{TfToken, VtValue};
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

pub struct Env {
    pub app: isaac_sim::SimulationApp,
    pub stage: Pin<Box<pxr::UsdStageWeakPtr>>,
    pub timeline: Pin<Box<omni::timeline::Timeline>>,
    pub mesh_filepaths: Vec<std::path::PathBuf>,
    pub n_envs: usize,
    pub joints: Vec<Pin<Box<pxr::UsdPrim>>>,
}

impl Env {
    pub fn new(mesh_dir: std::path::PathBuf, n_envs: usize) -> Self {
        // Launch the simulation app
        let launch_config = omni::kit::AppDesc::builder()
            .experience(std::path::Path::new(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/apps/omni.isaac.sim.rust.kit"
            )))
            .kit_args(
                omni::kit::AppDesc::kit_args_builder()
                    .headless(false)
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

        let mesh_filepaths = std::fs::read_dir(mesh_dir)
            .unwrap()
            .map(|res| res.map(|e| e.path()).unwrap())
            .collect_vec();

        let mut env = Self {
            app,
            stage,
            timeline,
            mesh_filepaths,
            n_envs,
            joints: vec![],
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
                Self::transform_peg(&prim_peg);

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

    pub fn step(&mut self, action: &[ActionSpace]) -> Vec<ObservationSpace> {
        (0..self.n_envs).for_each(|i| {
            ["transX", "transY", "transZ", "rotX", "rotY", "rotZ"]
                .iter()
                .zip(action[i])
                .for_each(|(axis, action)| {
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
        });

        let obs = self.get_obs();
        let rew = self.get_reward(&obs);
        let (terminated, truncated) = self.is_done(&obs);

        obs
    }

    pub fn reset(&mut self) -> Vec<ObservationSpace> {
        self.get_obs()
    }

    pub fn get_obs(&self) -> Vec<ObservationSpace> {
        vec![
            [
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
                0.0, 0.0,
            ];
            self.n_envs
        ]
    }

    pub fn get_reward(&self, obs: &[ObservationSpace]) -> Vec<RewardType> {
        vec![0.0; self.n_envs]
    }

    pub fn is_done(&self, obs: &[ObservationSpace]) -> (bool, bool) {
        (false, false)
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

    pub fn transform_peg(prim_peg: &pxr::UsdPrim) {
        // Transform peg above the hole
        let empty_tftoken = pxr::TfToken::new().within_box();
        let peg_xform = pxr::UsdGeomXformable::new(prim_peg).within_box();
        let mut translation = peg_xform
            .AddTranslateOp(
                pxr::UsdGeomXformOp_Precision::PrecisionFloat,
                &empty_tftoken,
                false,
            )
            .within_box();
        let new_pos = pxr::GfVec3f::new2(
            (rand::random::<f32>() - 0.5) * 0.1,
            (rand::random::<f32>() - 0.5) * 0.1,
            0.02,
        )
        .within_box();
        let res = translation.as_mut().set_vec3f(&new_pos);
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
                let damping = pxr::VtValue::from(4.0_f32);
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
