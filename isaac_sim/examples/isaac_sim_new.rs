//! Run isaac_sim app.
#![allow(unused_mut)]
#![allow(dead_code)]
#![allow(unused)]

use std::{
    ffi::{CStr, CString},
    ops::{Deref, DerefMut},
    sync::Arc,
};

use autocxx::WithinBox;
use isaac_sim::{isaac_sim_path, SimulationApp};
use omniverse::{carb, omni, pxr, ToCppString};
use openusd::pxr::{TfToken, UsdPhysicsTokensType, VtValue};
use rand::seq::SliceRandom;

const MAX_ENVS: usize = 5_usize.pow(2);
const RENEW_ENVS: bool = false;

fn main() {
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
    let mut context = omni::usd::UsdManager::create_context_default();

    let mut timeline = context.getTimeline();

    // Create a new stage if there is none yet
    let mut stage = if pxr::UsdUtilsStageCache::get().IsEmpty() {
        let is_success = context.as_mut().newStage1();
        assert!(is_success);

        // Create World Xform
        let mut stage = context.as_mut().getStage().within_box();
        let prim_path = pxr::SdfPath::try_from("/World").unwrap();
        let type_name = pxr::TfToken::try_from("Xform").unwrap();
        let prim = stage
            .as_deref_mut()
            .DefinePrim(&prim_path, &type_name)
            .within_box();
        stage.as_deref_mut().SetDefaultPrim(&prim);
        stage
    } else {
        context.as_mut().getStage().within_box()
    };

    let mut cache = pxr::UsdUtilsStageCache::get();
    let mut id = cache.as_mut().Insert(AsRef::as_ref(&stage)).within_box();
    let id: i64 = id.deref().into();

    // let mut fabric_id = omniverse::usdrt_fabric::UsdStageId::new1(id as u64).within_box();
    // let mut usdrt_stage = omniverse::usdrt::UsdStage::Attach(
    //     &fabric_id,
    //     omniverse::usdrt_fabric::StageReaderWriterId::new().within_box(),
    // );

    let default_prim = stage.as_mut().GetDefaultPrim().within_box();

    // Define physics scene
    let mut physics_scene = pxr::UsdPhysicsScene::Define(
        AsRef::as_ref(&stage),
        &default_prim
            .GetPath()
            .within_box()
            .AppendPath(&pxr::SdfPath::try_from("physics").unwrap())
            .within_box()
            .AppendPath(&pxr::SdfPath::try_from("scene").unwrap())
            .within_box(),
    )
    .within_box();

    // Disable gravity
    let mut attr = physics_scene
        .CreateGravityMagnitudeAttr(&VtValue::from(0.0_f32), false)
        .within_box();
    attr.Set1(
        &VtValue::from(0.0_f32),
        pxr::UsdTimeCode::Default().within_box(),
    );

    let mesh_dir = std::path::Path::new("target/_meshes");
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
                &pxr::SdfPath::try_from(format!("module_peg_in_hole_{i}").as_str()).unwrap(),
            )
            .within_box();
        let type_name = pxr::TfToken::try_from("Xform").unwrap();
        let prim = stage
            .as_deref_mut()
            .DefinePrim(&prim_path, &type_name)
            .within_box();

        let path_peg = prim_path
            .AppendPath(&pxr::SdfPath::try_from("peg").unwrap())
            .within_box();
        let path_hole = prim_path
            .AppendPath(&pxr::SdfPath::try_from("hole").unwrap())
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
            .AppendPath(&pxr::SdfPath::try_from("physics").unwrap())
            .within_box()
            .AppendPath(&pxr::SdfPath::try_from("collision_groups").unwrap())
            .within_box()
            .AppendPath(&pxr::SdfPath::try_from(format!("group_{i}").as_str()).unwrap())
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
                .AppendPath(&pxr::SdfPath::try_from("physics").unwrap())
                .within_box()
                .AppendPath(&pxr::SdfPath::try_from("collision_groups").unwrap())
                .within_box()
                .AppendPath(&pxr::SdfPath::try_from(format!("group_{j}").as_str()).unwrap())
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
        //         .within_box(), // .AppendPath(&pxr::SdfPath::try_from("peg_mesh").unwrap())
        //     // .within_box()
        //     pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
        // );
        // includes_rel.as_mut().AddTarget(
        //     &path_hole
        //         .AppendPath(&pxr::SdfPath::try_from("hole_mesh").unwrap())
        //         .within_box(),
        //     pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
        // );

        // Select a random mesh from mesh dir
        let mesh_path = mesh_files.choose(&mut rand::thread_rng()).unwrap();

        let reference_peg = pxr::SdfReference::new(
            &mesh_path.to_string_lossy().into_cpp(),
            &pxr::SdfPath::try_from("/module/peg").unwrap(),
            &pxr::SdfLayerOffset::new(0.0, 1.0).within_box(),
            &pxr::VtDictionary::new(),
        )
        .within_box();
        let reference_hole = pxr::SdfReference::new(
            &mesh_path.to_string_lossy().into_cpp(),
            &pxr::SdfPath::try_from("/module/hole").unwrap(),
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
            .GetChild(&pxr::TfToken::try_from("peg_mesh").unwrap())
            .within_box();
        let mut prim_hole_mesh = prim_hole
            .GetChild(&pxr::TfToken::try_from("hole_mesh").unwrap())
            .within_box();

        // Add Rigid body APIs
        let mut peg_rigid_body_api = pxr::UsdPhysicsRigidBodyAPI::Apply(&prim_peg).within_box();

        let bb_vt = VtValue::from([0.0_f32, 0.0, -1.0]);

        let mut attr = peg_rigid_body_api
            .as_mut()
            .CreateVelocityAttr(&bb_vt, false)
            .within_box();

        let mut attr = peg_rigid_body_api.as_mut().GetVelocityAttr().within_box();
        attr.as_mut()
            .Set1(&bb_vt, pxr::UsdTimeCode::Default().within_box());

        // Add mass API for peg
        let mut peg_mass_api = pxr::UsdPhysicsMassAPI::Apply(&prim_peg).within_box();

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
            .CreateApproximationAttr(&VtValue::from(TfToken::try_from("sdf").unwrap()), false)
            .within_box();
        let mut attr = peg_mesh_collision_api
            .as_mut()
            .GetApproximationAttr()
            .within_box();
        attr.as_mut().Set1(
            &VtValue::from(TfToken::try_from("sdf").unwrap()),
            pxr::UsdTimeCode::Default().within_box(),
        );

        let is_success = prim_peg.as_mut().ApplyAPI(pxr::TfType::FindByName(
            &"PhysxSchemaPhysxSDFMeshCollisionAPI".into_cpp(),
        ));
        assert!(is_success);

        prim_peg
            .as_mut()
            .GetAttribute(&TfToken::try_from("physxSDFMeshCollision:sdfResolution").unwrap())
            .within_box()
            .Set1(
                &VtValue::from(32_i32),
                pxr::UsdTimeCode::Default().within_box(),
            );

        // // Attempt to get APIs directly though usdrt -> Creating the APIs does not work, but setting attributes works (tested with sdfresolution)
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

        // dbg!(usdrt_prim_peg.GetPath().within_box().GetText());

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

        // Add collision APIs for hole
        let mut hole_collision_api = pxr::UsdPhysicsCollisionAPI::Apply(&prim_hole).within_box();

        let empty_tftoken = pxr::TfToken::new().within_box();
        let peg_xform = pxr::UsdGeomXformable::new(&prim_peg).within_box();
        let mut translation = peg_xform
            .AddTranslateOp(
                pxr::UsdGeomXformOp_Precision::PrecisionFloat,
                &empty_tftoken,
                false,
            )
            .within_box();
        let new_pos = pxr::GfVec3f::new2(0.0, 0.0, 0.1).within_box();
        translation.as_mut().set_vec3f(&new_pos);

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
            (i % (MAX_ENVS as f32).sqrt() as usize) as f32 * 0.2,
            (i / (MAX_ENVS as f32).sqrt() as usize) as f32 * 0.2,
            0.0,
        )
        .within_box();
        translation.as_mut().set_vec3f(&new_pos);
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
                "Prim: {:?} ({:?})",
                unsafe {
                    std::ffi::CStr::from_ptr(prim.GetPath().within_box().GetText())
                        .to_str()
                        .unwrap()
                },
                unsafe {
                    std::ffi::CStr::from_ptr(prim.GetTypeName().GetText())
                        .to_str()
                        .unwrap()
                }
            );
        }
    }

    let mut counter = 0;
    while app.is_running() {
        // Update the app
        app.update();

        // Update only if the app is running
        if !timeline.isPlaying() {
            continue;
        }

        counter += 1;

        // Apply random velocity to the pegs
        println!("{counter}");
        if counter % 100 == 0 {
            for i in 0..MAX_ENVS {
                let prim_path = default_prim
                    .GetPath()
                    .within_box()
                    .AppendPath(
                        &pxr::SdfPath::try_from(format!("module_peg_in_hole_{i}").as_str())
                            .unwrap(),
                    )
                    .within_box();
                let mut prim_peg = stage
                    .as_deref_mut()
                    .GetPrimAtPath(
                        &prim_path
                            .AppendPath(&pxr::SdfPath::try_from("peg").unwrap())
                            .within_box(),
                    )
                    .within_box();

                let mut peg_rigid_body_api =
                    pxr::UsdPhysicsRigidBodyAPI::Apply(&prim_peg).within_box();
                let mut attr = peg_rigid_body_api.as_mut().GetVelocityAttr().within_box();
                let bb_vt = VtValue::from([
                    (rand::random::<f32>() - 0.5) * 0.0,
                    (rand::random::<f32>() - 0.5) * 0.0,
                    (rand::random::<f32>() - 0.5) * 0.0,
                ]);
                attr.as_mut()
                    .Set1(&bb_vt, pxr::UsdTimeCode::Default().within_box());

                let mut attr = peg_rigid_body_api
                    .as_mut()
                    .GetAngularVelocityAttr()
                    .within_box();
                let bb_va = VtValue::from([
                    (rand::random::<f32>() - 0.5) * 100.0,
                    (rand::random::<f32>() - 0.5) * 100.0,
                    (rand::random::<f32>() - 0.5) * 100.0,
                ]);
                attr.as_mut()
                    .Set1(&bb_va, pxr::UsdTimeCode::Default().within_box());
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
        //             "Prim: {:?} ({:?})",
        //             unsafe {
        //                 std::ffi::CStr::from_ptr(prim.GetPath().within_box().GetText())
        //                     .to_str()
        //                     .unwrap()
        //             },
        //             unsafe {
        //                 std::ffi::CStr::from_ptr(prim.GetTypeName().GetText())
        //                     .to_str()
        //                     .unwrap()
        //             }
        //         );
        //     }
        // }
    }
}
