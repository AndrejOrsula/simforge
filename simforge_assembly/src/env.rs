use std::{
    ffi::{CStr, CString},
    ops::{Deref, DerefMut},
    pin::Pin,
    sync::Arc,
};

use autocxx::{cxx::SharedPtr, WithinBox};
use isaac_sim::{isaac_sim_path, SimulationApp};
use omniverse::{
    carb,
    omni::{self, timeline::Timeline},
    pxr, ToCppString,
};
use pxr::{TfToken, UsdPhysicsTokensType, VtValue};
use rand::seq::SliceRandom;

const MAX_ENVS: usize = 10_usize.pow(2);
const RENEW_ENVS: bool = false;

pub struct Env {
    pub app: SimulationApp,
    pub stage: Pin<Box<pxr::UsdStageWeakPtr>>,
    pub timeline: Pin<Box<Timeline>>,
}

impl Env {
    pub fn new() -> Self {
        // Launch the simulation app
        let launch_config = omni::kit::AppDesc::builder()
            .experience(std::path::Path::new(
                // concat!(env!("CARGO_MANIFEST_DIR"), "/apps/omni.simforge.kit"),
                concat!(env!("CARGO_MANIFEST_DIR"), "/apps/omni.isaac.sim.rust.kit"),
                // &omniverse::carb_app_path()
                //     .join("apps")
                //     .join("omni.app.full.kit"),
                // &isaac_sim::isaac_sim_path()
                //     .join("apps")
                //     .join("omni.isaac.sim.python.kit"),
            ))
            .kit_args(
                omni::kit::AppDesc::kit_args_builder()
                    .headless(false)
                    .ext_folder(isaac_sim_path().join("apps"))
                    .ext_folder(isaac_sim_path().join("exts"))
                    .ext_folder(isaac_sim_path().join("extscache"))
                    .ext_folder(isaac_sim_path().join("extsPhysics"))
                    .build(),
            )
            .build()
            .unwrap();
        let mut app = SimulationApp::new(&launch_config).unwrap();
        let mut context = unsafe {
            Box::into_pin(Box::from_raw(omni::usd::UsdManager::createContext(
                &"".into_cpp(),
            )))
        };

        let mut timeline = context.getTimeline();
        let mut timeline: Pin<Box<omni::timeline::Timeline>> = unsafe {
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
            let prim_path = pxr::SdfPath::new1(&"/World".into_cpp()).within_box();
            let type_name = pxr::TfToken::new3(&"Xform".into_cpp()).within_box();
            let prim = stage
                .as_deref_mut()
                .DefinePrim(&prim_path, &type_name)
                .within_box();
            stage.as_deref_mut().SetDefaultPrim(&prim);
            stage
        } else {
            context.as_mut().getStage().within_box()
        };

        let default_prim = stage.as_mut().GetDefaultPrim().within_box();

        // Define physics scene
        let physics_scene_path = default_prim
            .GetPath()
            .within_box()
            .AppendPath(&pxr::SdfPath::new1(&"physics".into_cpp()).within_box())
            .within_box()
            .AppendPath(&pxr::SdfPath::new1(&"scene".into_cpp()).within_box())
            .within_box();
        let mut physics_scene =
            pxr::UsdPhysicsScene::Define(AsRef::as_ref(&stage), &physics_scene_path).within_box();

        // Disable gravity
        let mut attr = physics_scene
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

        Self {
            app,
            stage,
            timeline,
        }
    }
}

fn main() {
    let Env {
        mut app,
        mut stage,
        mut timeline,
    } = Env::new();

    let mut cache = pxr::UsdUtilsStageCache::Get1();
    let mut stage_id = cache.as_mut().Insert(AsRef::as_ref(&stage)).within_box();
    let stage_id_i64: i64 = stage_id.deref().into();

    // let mut fabric_id = omniverse::usdrt_fabric::UsdStageId::new1(id as u64).within_box();
    // let mut usdrt_stage = omniverse::usdrt::UsdStage::Attach(
    //     &fabric_id,
    //     omniverse::usdrt_fabric::StageReaderWriterId::new().within_box(),
    // );

    let default_prim = stage.as_mut().GetDefaultPrim().within_box();

    // // Define physics scene
    // let physics_scene_path = default_prim
    //     .GetPath()
    //     .within_box()
    //     .AppendPath(&pxr::SdfPath::new1(&"physics".into_cpp()).within_box())
    //     .within_box()
    //     .AppendPath(&pxr::SdfPath::new1(&"scene".into_cpp()).within_box())
    //     .within_box();
    // let mut physics_scene =
    //     pxr::UsdPhysicsScene::Define(AsRef::as_ref(&stage), &physics_scene_path).within_box();

    // // Disable gravity
    // let mut attr = physics_scene
    //     .CreateGravityMagnitudeAttr(&VtValue::from(0.0_f32), false)
    //     .within_box();
    // attr.Set1(
    //     &VtValue::from(0.0_f32),
    //     pxr::UsdTimeCode::Default().within_box(),
    // );
    // let is_success = stage
    //     .GetPrimAtPath(&physics_scene_path)
    //     .within_box()
    //     .ApplyAPI(pxr::TfType::FindByName(
    //         &"PhysxSchemaPhysxSceneAPI".into_cpp(),
    //     ));
    // assert!(is_success);

    // // Set time step
    // stage
    //     .GetPrimAtPath(&physics_scene_path)
    //     .within_box()
    //     .as_mut()
    //     .GetAttribute(&TfToken::new3(&"physxScene:timeStepsPerSecond".into_cpp()).within_box())
    //     .within_box()
    //     .Set1(
    //         &VtValue::from(100_u32),
    //         pxr::UsdTimeCode::Default().within_box(),
    //     );

    // let mesh_dir = std::path::Path::new("target/_meshes");
    // let mesh_dir = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../_meshes"));
    let mesh_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("assets")
        .join("meshes");
    let mesh_files = std::fs::read_dir(mesh_dir)
        .unwrap()
        .map(|res| res.map(|e| e.path()))
        .collect::<Result<Vec<_>, std::io::Error>>()
        .unwrap();

    for i in 0..MAX_ENVS {
        let prim_path = default_prim
            .GetPath()
            .within_box()
            .AppendPath(
                &pxr::SdfPath::new1(&format!("module_peg_in_hole_{i}").into_cpp()).within_box(),
            )
            .within_box();
        let type_name = pxr::TfToken::new3(&"Xform".into_cpp()).within_box();
        let prim = stage
            .as_deref_mut()
            .DefinePrim(&prim_path, &type_name)
            .within_box();

        let path_peg = prim_path
            .AppendPath(&pxr::SdfPath::new1(&"peg".into_cpp()).within_box())
            .within_box();
        let path_hole = prim_path
            .AppendPath(&pxr::SdfPath::new1(&"hole".into_cpp()).within_box())
            .within_box();

        let mut prim_peg = stage
            .as_deref_mut()
            .DefinePrim(&path_peg, &type_name)
            .within_box();
        let prim_hole = stage
            .as_deref_mut()
            .DefinePrim(&path_hole, &type_name)
            .within_box();

        let cgroup_path = default_prim
            .GetPath()
            .within_box()
            .AppendPath(&pxr::SdfPath::new1(&"physics".into_cpp()).within_box())
            .within_box()
            .AppendPath(&pxr::SdfPath::new1(&"collision_groups".into_cpp()).within_box())
            .within_box()
            .AppendPath(&pxr::SdfPath::new1(&format!("group_{i}").into_cpp()).within_box())
            .within_box();
        // let mut collision_group =
        //     pxr::UsdPhysicsCollisionGroup::Get(stage.deref().into(), &cgroup_path).within_box();
        let mut collision_group =
            pxr::UsdPhysicsCollisionGroup::Define(AsRef::as_ref(&stage), &cgroup_path).within_box();
        let mut colliders: std::pin::Pin<Box<pxr::UsdCollectionAPI>> =
            collision_group.GetCollidersCollectionAPI().within_box();
        let mut includes_rel = colliders.as_mut().CreateIncludesRel().within_box();
        includes_rel.as_mut().AddTarget(
            &prim_path,
            pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
        );
        // let mut excludes_rel = colliders.as_mut().CreateExcludesRel().within_box();
        let mut filtered_rel = collision_group.CreateFilteredGroupsRel().within_box();
        for j in 0..MAX_ENVS {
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

        // includes_rel.as_mut().AddTarget(
        //     &prim_path,
        //     pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
        // );
        // includes_rel.as_mut().AddTarget(
        //     &path_peg
        //         .within_box(), // .AppendPath(&pxr::SdfPath::new1(&"peg_mesh".into_cpp()).within_box())
        //     // .within_box()
        //     pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
        // );
        // includes_rel.as_mut().AddTarget(
        //     &path_hole
        //         .AppendPath(&pxr::SdfPath::new1(&"hole_mesh".into_cpp()).within_box())
        //         .within_box(),
        //     pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
        // );

        // Select a random mesh from mesh dir
        let mesh_path = mesh_files.choose(&mut rand::thread_rng()).unwrap();

        let reference_peg = pxr::SdfReference::new(
            &mesh_path.to_string_lossy().into_cpp(),
            &pxr::SdfPath::new1(&"/module/peg".into_cpp()).within_box(),
            &pxr::SdfLayerOffset::new(0.0, 1.0).within_box(),
            &pxr::VtDictionary::new(),
        )
        .within_box();
        let reference_hole = pxr::SdfReference::new(
            &mesh_path.to_string_lossy().into_cpp(),
            &pxr::SdfPath::new1(&"/module/hole".into_cpp()).within_box(),
            &pxr::SdfLayerOffset::new(0.0, 1.0).within_box(),
            &pxr::VtDictionary::new(),
        )
        .within_box();

        prim_peg.GetReferences().within_box().as_mut().AddReference(
            &reference_peg,
            pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
        );
        prim_hole
            .GetReferences()
            .within_box()
            .as_mut()
            .AddReference(
                &reference_hole,
                pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
            );

        let mut prim_peg_mesh = prim_peg
            .GetChild(&pxr::TfToken::new3(&"peg_mesh".into_cpp()).within_box())
            .within_box();
        let mut prim_hole_mesh = prim_hole
            .GetChild(&pxr::TfToken::new3(&"hole_mesh".into_cpp()).within_box())
            .within_box();

        // Add collision APIs for hole
        let mut hole_collision_api = pxr::UsdPhysicsCollisionAPI::Apply(&prim_hole).within_box();

        // Add collision APIs for peg
        let mut peg_collision_api = pxr::UsdPhysicsCollisionAPI::Apply(&prim_peg).within_box();
        let mut peg_mesh_collision_api =
            pxr::UsdPhysicsMeshCollisionAPI::Apply(&prim_peg).within_box();

        // let mut vtvalue = pxr::VtValue::new().within_box();
        // TODO: Support setting vtvalue as an arbitrary type

        // let bb = CString::new("boundingSphere").unwrap();
        // let bb_c = bb.as_c_str();

        let mut attr = peg_mesh_collision_api
            .as_mut()
            .CreateApproximationAttr(
                &VtValue::from(TfToken::new3(&"sdf".into_cpp()).within_box().deref()),
                false,
            )
            .within_box();
        let mut attr = peg_mesh_collision_api
            .as_mut()
            .GetApproximationAttr()
            .within_box();
        attr.as_mut().Set1(
            &VtValue::from(TfToken::new3(&"sdf".into_cpp()).within_box().deref()),
            pxr::UsdTimeCode::Default().within_box(),
        );

        let is_success = prim_peg.as_mut().ApplyAPI(pxr::TfType::FindByName(
            &"PhysxSchemaPhysxSDFMeshCollisionAPI".into_cpp(),
        ));
        assert!(is_success);

        prim_peg
            .as_mut()
            .GetAttribute(
                &TfToken::new3(&"physxSDFMeshCollision:sdfResolution".into_cpp()).within_box(),
            )
            .within_box()
            .Set1(
                &VtValue::from(32_i32),
                pxr::UsdTimeCode::Default().within_box(),
            );

        //////////// Attempt to get APIs directly though usdrt -> Creating the APIs does not work, but setting attributes works (tested with sdfresolution)
        // let mut usdrt_stage = omniverse::usdrt::UsdStage::Attach(
        //     &fabric_id,
        //     omniverse::usdrt_fabric::StageReaderWriterId::new().within_box(),
        // );
        // let mut usdrt_prim_peg = usdrt_stage
        //     .GetPrimAtPath(
        //         &omniverse::usdrt::SdfPath::new4(
        //             &format!("/World/module_peg_in_hole_{i}/peg").into_cpp(),
        //         )
        //         .within_box(),
        //     )
        //     .within_box();
        // assert!(usdrt_prim_peg.IsValid());

        // // let mut peg_physx_collision_api =
        // //     omniverse::usdrt::PhysxSchemaPhysxCollisionAPI::new(&usdrt_prim_peg).within_box();

        // // let mut peg_physx_triangle_mesh_collision_api =
        // //     omniverse::usdrt::PhysxSchemaPhysxTriangleMeshCollisionAPI::new(&usdrt_prim_peg)
        // //         .within_box();

        // let mut peg_physx_sdf_collision_api =
        //     omniverse::usdrt::PhysxSchemaPhysxSDFMeshCollisionAPI::new(&usdrt_prim_peg)
        //         .within_box();

        // let mut attr = peg_physx_sdf_collision_api
        //     .as_mut()
        //     .CreateSdfResolutionAttr()
        //     .within_box();
        // let mut attr = peg_physx_sdf_collision_api
        //     .as_mut()
        //     .GetSdfResolutionAttr()
        //     .within_box();
        // attr.as_mut().set_i32(64);

        // usdrt_stage.WriteToStage();
        /////////////

        // Add Rigid body APIs
        let mut peg_rigid_body_api = pxr::UsdPhysicsRigidBodyAPI::Apply(&prim_peg).within_box();

        let is_success = prim_peg.as_mut().ApplyAPI(pxr::TfType::FindByName(
            &"PhysxSchemaPhysxRigidBodyAPI".into_cpp(),
        ));
        assert!(is_success);
        prim_peg
            .as_mut()
            .GetAttribute(&TfToken::new3(&"physxRigidBody:linearDamping".into_cpp()).within_box())
            .within_box()
            .Set1(
                &VtValue::from(0.0_f32),
                pxr::UsdTimeCode::Default().within_box(),
            );
        prim_peg
            .as_mut()
            .GetAttribute(&TfToken::new3(&"physxRigidBody:angularDamping".into_cpp()).within_box())
            .within_box()
            .Set1(
                &VtValue::from(0.0_f32),
                pxr::UsdTimeCode::Default().within_box(),
            );
        prim_peg
            .as_mut()
            .GetAttribute(&TfToken::new3(&"physxRigidBody:sleepThreshold".into_cpp()).within_box())
            .within_box()
            .Set1(
                &VtValue::from(0.0_f32),
                pxr::UsdTimeCode::Default().within_box(),
            );
        prim_peg
            .as_mut()
            .GetAttribute(
                &TfToken::new3(&"physxRigidBody:stabilizationThreshold".into_cpp()).within_box(),
            )
            .within_box()
            .Set1(
                &VtValue::from(0.0_f32),
                pxr::UsdTimeCode::Default().within_box(),
            );

        // Add mass API for peg
        let mut peg_mass_api = pxr::UsdPhysicsMassAPI::Apply(&prim_peg).within_box();

        // Transform peg above the hole
        let empty_tftoken = pxr::TfToken::new().within_box();
        let peg_xform = pxr::UsdGeomXformable::new(&prim_peg).within_box();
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
        // let new_pos = pxr::GfVec3f::new2(0.0, 0.0, 0.05).within_box();
        translation.as_mut().set_vec3f(&new_pos);

        // Transform the peg-in-hole module into its position (similar to what clone does)
        let empty_tftoken = pxr::TfToken::new().within_box();
        let prim_xform = pxr::UsdGeomXformable::new(&prim).within_box();
        let mut translation = prim_xform
            .AddTranslateOp(
                pxr::UsdGeomXformOp_Precision::PrecisionFloat,
                &empty_tftoken,
                false,
            )
            .within_box();
        let new_pos = pxr::GfVec3f::new2(
            (i % (MAX_ENVS as f32).sqrt() as usize) as f32 * 0.25,
            (i / (MAX_ENVS as f32).sqrt() as usize) as f32 * 0.25,
            0.0,
        )
        .within_box();
        translation.as_mut().set_vec3f(&new_pos);

        // // Set initial velocity of the peg
        // let bb_vt = VtValue::from([0.0_f32, 0.0, -1.0]);
        // let mut attr = peg_rigid_body_api
        //     .as_mut()
        //     .CreateVelocityAttr(&bb_vt, false)
        //     .within_box();

        // let mut attr = peg_rigid_body_api.as_mut().GetVelocityAttr().within_box();
        // attr.as_mut()
        //     .Set1(&bb_vt, pxr::UsdTimeCode::Default().within_box());

        // // Mark the module as articulation root
        // let mut articulation_root =
        //     pxr::UsdPhysicsArticulationRootAPI::Apply(&prim_peg).within_box();
        // let is_success = prim_peg.as_mut().ApplyAPI(pxr::TfType::FindByName(
        //     &"PhysxSchemaPhysxArticulationAPI".into_cpp(),
        // ));
        // assert!(is_success);
        // prim_peg
        //     .as_mut()
        //     .GetAttribute(
        //         &TfToken::new3(&"physxArticulation:enabledSelfCollisions".into_cpp()).within_box(),
        //     )
        //     .within_box()
        //     .Set1(
        //         &VtValue::from(true),
        //         pxr::UsdTimeCode::Default().within_box(),
        //     );
        // prim_peg
        //     .as_mut()
        //     .GetAttribute(
        //         &TfToken::new3(&"physxArticulation:sleepThreshold".into_cpp()).within_box(),
        //     )
        //     .within_box()
        //     .Set1(
        //         &VtValue::from(0.0_f32),
        //         pxr::UsdTimeCode::Default().within_box(),
        //     );
        // prim_peg
        //     .as_mut()
        //     .GetAttribute(
        //         &TfToken::new3(&"physxArticulation:stabilizationThreshold".into_cpp()).within_box(),
        //     )
        //     .within_box()
        //     .Set1(
        //         &VtValue::from(0.0_f32),
        //         pxr::UsdTimeCode::Default().within_box(),
        //     );

        // Create a 6D joint between the peg and the hole
        let joint_path = path_peg
            .AppendPath(&pxr::SdfPath::new1(&"joint".into_cpp()).within_box())
            .within_box();
        let mut joint =
            pxr::UsdPhysicsJoint::Define(AsRef::as_ref(&stage), &joint_path).within_box();
        joint.as_mut().CreateBody0Rel().within_box().AddTarget(
            &prim_path,
            pxr::UsdListPosition::UsdListPositionFrontOfPrependList,
        );
        joint.as_mut().CreateBody1Rel().within_box().AddTarget(
            &path_peg,
            pxr::UsdListPosition::UsdListPositionFrontOfPrependList,
        );
        joint
            .CreateCollisionEnabledAttr(&VtValue::from(true), false)
            .within_box()
            .Set1(
                &VtValue::from(true),
                pxr::UsdTimeCode::Default().within_box(),
            );

        // Add driver API for the joint
        for axis in ["transX", "transY", "transZ", "rotX", "rotY", "rotZ"] {
            let mut tx = pxr::UsdPhysicsDriveAPI::Apply(
                &stage.GetPrimAtPath(&joint_path).within_box(),
                &pxr::TfToken::new3(&axis.into_cpp()).within_box(),
            )
            .within_box();

            tx.CreateDampingAttr(&pxr::VtValue::from(2.0_f32.powi(2)), false)
                .within_box()
                .Set1(
                    &pxr::VtValue::from(2.0_f32.powi(2)),
                    pxr::UsdTimeCode::Default().within_box(),
                );
            let mode = "acceleration";
            // let mode = "effort";
            tx.CreateTypeAttr(
                &pxr::VtValue::from(pxr::TfToken::new3(&mode.into_cpp()).within_box().deref()),
                false,
            )
            .within_box()
            .Set1(
                &pxr::VtValue::from(pxr::TfToken::new3(&mode.into_cpp()).within_box().deref()),
                pxr::UsdTimeCode::Default().within_box(),
            );
            tx.CreateTargetVelocityAttr(&pxr::VtValue::from(0.0_f32), false)
                .within_box()
                .Set1(
                    &pxr::VtValue::from(0.0_f32),
                    pxr::UsdTimeCode::Default().within_box(),
                );
        }
    }

    // Print all prims in the stage
    {
        let mut primrange = pxr::UsdPrimRange::AllPrims(
            &stage
                .as_deref_mut()
                .GetPrimAtPath(&default_prim.GetPath().within_box())
                .within_box(),
        )
        .within_box();
        println!("\n");
        for prim in primrange.as_mut().iter() {
            println!(
                "Prim: {} [{}]",
                prim.GetPath().within_box(),
                prim.GetTypeName(),
            );
        }
    }

    // stage.as_deref_mut().SetStartTimeCode(
    //     pxr::UsdTimeCode::new(timeline.as_mut().timeToTimeCode(0.0))
    //         .within_box()
    //         .GetValue(),
    // );
    // stage.as_deref_mut().SetEndTimeCode(
    //     pxr::UsdTimeCode::new(timeline.as_mut().timeToTimeCode(100.0))
    //         .within_box()
    //         .GetValue(),
    // );
    // stage
    //     .as_deref_mut()
    //     .SetFramesPerSecond(pxr::UsdTimeCode::new(100.0).within_box().GetValue());
    // // stage
    // //     .as_deref_mut()
    // //     .SetTimeCodesPerSecond(pxr::UsdTimeCode::new(100.0).within_box().GetValue());

    // let mut physx_interface =
    //     std::mem::ManuallyDrop::new(omni::physx::IPhysx::tryAcquireExistingInterface().unwrap());
    // let mut physx_simulation = std::mem::ManuallyDrop::new(
    //     omni::physx::IPhysxSimulation::tryAcquireExistingInterface().unwrap(),
    // );

    // Note: this does not seem to work and makes the object not move
    // physx_simulation.as_mut().attachStage(stage_id_i64);
    // physx_simulation.as_mut().detachStage();

    // physx_interface.as_mut().forceLoadPhysicsFromUsd();
    // physx_interface.as_mut().startSimulation();

    timeline.as_mut().setStartTime(0.0);
    timeline.as_mut().setEndTime(100000.0);

    timeline.as_mut().setTimeCodesPerSecond(100.0);
    timeline.as_mut().setTargetFramerate(100.0);
    // timeline.as_mut().setPlayEveryFrame(false);
    // timeline.as_mut().setPrerolling(false);

    let timecode0 = timeline.timeToTimeCode(0.0);
    let timecodet = timeline.timeToTimeCode(100000.0);
    timeline.as_mut().play(timecode0, timecodet, false);

    let mut settings = carb::settings::ISettings::tryAcquireExistingInterface().unwrap();
    let prop = std::ffi::CString::new("/app/player/playSimulations").unwrap();

    let mut counter = 1;
    let mut sign = 1.0;
    while app.is_running() {
        // Update the app
        // unsafe {
        //     settings.as_mut().setInt(prop.as_ptr(), 0);
        // };
        app.update();
        // unsafe {
        //     settings.as_mut().setInt(prop.as_ptr(), 1);
        // };

        // Update only if the app is running
        if timeline.isStopped() {
            counter = 1;
        }
        if !timeline.isPlaying() {
            continue;
        }

        // let scene_path: u64 = dbg!(physics_scene_path.GetText() as _);

        // for i in 0..20 {
        //     physx_interface
        //         .as_mut()
        //         .updateSimulation(1.0 / 100.0, (counter as f32 * 1.0 / 100.0) as _);
        //     counter += 1;
        // }
        // physx_interface
        //     .as_mut()
        //     .updateSimulation(1.0 / 100.0, (counter as f32 * 1.0 / 100.0) as _);
        // physx_interface.as_mut().updateTransformations(true, true);

        // physx_interface.as_mut().updateSimulationScene(
        //     scene_path,
        //     1.0 / 100.0,
        //     (counter as f32 * 1.0 / 100.0) as _,
        // );
        // physx_interface
        //     .as_mut()
        //     .updateTransformationsScene(scene_path, true, true);

        // physx_simulation
        //     .as_mut()
        //     .simulate(1.0 / 100.0, (counter as f32 * 1.0 / 100.0) as _);
        // physx_simulation.as_mut().fetchResults();

        // physx_simulation.as_mut().simulateScene(
        //     scene_path,
        //     1.0 / 100.0,
        //     (counter as f32 * 1.0 / 100.0) as _,
        // );
        // physx_simulation.as_mut().fetchResultsScene(scene_path);

        // for i in 0..1 {
        // timeline
        //     .as_mut()
        //     .setCurrentTime(counter as f64 * 1.0 / 100.0);
        // }

        // Apply random velocity to the pegs
        println!(
            "{counter} | {} ({} -> {}) | {}, {}",
            timeline.getCurrentTime(),
            timeline.getStartTime(),
            timeline.getEndTime(),
            timeline.getTicksPerSecond(),
            timeline.getTargetFramerate(),
        );
        if counter % 10 == 0 {
            for i in 0..MAX_ENVS {
                let prim_path = default_prim
                    .GetPath()
                    .within_box()
                    .AppendPath(
                        &pxr::SdfPath::new1(&format!("module_peg_in_hole_{i}").into_cpp())
                            .within_box(),
                    )
                    .within_box();
                let path_peg = prim_path
                    .AppendPath(&pxr::SdfPath::new1(&"peg".into_cpp()).within_box())
                    .within_box();
                let mut prim_peg = stage.as_deref_mut().GetPrimAtPath(&path_peg).within_box();

                let joint_path = path_peg
                    .AppendPath(&pxr::SdfPath::new1(&"joint".into_cpp()).within_box())
                    .within_box();
                for axis in ["transX", "transY", "transZ", "rotX", "rotY", "rotZ"] {
                    let mut tx = pxr::UsdPhysicsDriveAPI::Get1(
                        &stage.GetPrimAtPath(&joint_path).within_box(),
                        &pxr::TfToken::new3(&axis.into_cpp()).within_box(),
                    )
                    .within_box();

                    let val: f32 = if axis.contains("trans") {
                        rand::random()
                    } else {
                        rand::random::<f32>() * 360.0
                    };
                    let sign = if rand::random::<bool>() { 1.0 } else { -1.0 };

                    tx.CreateTargetVelocityAttr(&pxr::VtValue::from(1.0_f32), false)
                        .within_box()
                        .Set1(
                            &pxr::VtValue::from(sign * val),
                            pxr::UsdTimeCode::Default().within_box(),
                        );
                }

                // sign *= -1.0;

                //         // let mut peg_rigid_body_api =
                //         //     pxr::UsdPhysicsRigidBodyAPI::Apply(&prim_peg).within_box();
                //         // let mut attr = peg_rigid_body_api.as_mut().GetVelocityAttr().within_box();
                //         // let bb_vt = VtValue::from([
                //         //     (rand::random::<f32>() - 0.5) * 0.0,
                //         //     (rand::random::<f32>() - 0.5) * 0.0,
                //         //     (rand::random::<f32>() - 0.5) * 0.0,
                //         // ]);
                //         // attr.as_mut()
                //         //     .Set1(&bb_vt, pxr::UsdTimeCode::Default().within_box());

                //         // let mut attr = peg_rigid_body_api
                //         //     .as_mut()
                //         //     .GetAngularVelocityAttr()
                //         //     .within_box();
                //         // let bb_va = VtValue::from([
                //         //     (rand::random::<f32>() - 0.5) * 100.0,
                //         //     (rand::random::<f32>() - 0.5) * 100.0,
                //         //     (rand::random::<f32>() - 0.5) * 100.0,
                //         // ]);
                //         // attr.as_mut()
                //         //     .Set1(&bb_va, pxr::UsdTimeCode::Default().within_box());
            }
        }

        // // Print all prims in the stage
        // if counter % 1000 == 0 {
        //     let mut primrange = pxr::UsdPrimRange::AllPrims(
        //         &stage
        //             .as_deref_mut()
        //             .GetPrimAtPath(&default_prim.GetPath().within_box())
        //             .within_box(),
        //     )
        //     .within_box();
        //     println!("\n");
        //     for prim in primrange.as_mut().iter() {
        //         println!(
        //             "Prim: {} [{}]",
        //             prim.GetPath().within_box(),
        //             prim.GetTypeName(),
        //         );
        //     }
        // }
        counter += 1;
    }
}
