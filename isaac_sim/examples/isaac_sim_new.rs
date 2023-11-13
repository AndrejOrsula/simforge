//! Run isaac_sim app.

use std::ops::{Deref, DerefMut};

use autocxx::WithinBox;
use isaac_sim::SimulationApp;
use omniverse::{carb, omni, pxr, ToCppString};
use rand::seq::SliceRandom;

const MAX_ENVS: usize = 15_usize.pow(2);
const RENEW_ENVS: bool = false;

fn main() {
    // Launch the simulation app
    let launch_config = omni::kit::AppDesc::builder()
        .experience(std::path::Path::new(
            // concat!(env!("CARGO_MANIFEST_DIR"), "/apps/omni.simforge.kit"),
            // &omniverse::carb_app_path()
            //     .join("apps")
            //     .join("omni.app.full.kit"),
            &isaac_sim::isaac_sim_path()
                .join("apps")
                .join("omni.isaac.sim.python.kit"),
        ))
        .kit_args(
            omni::kit::AppDesc::kit_args_builder()
                .headless(false)
                .build()
                .unwrap(),
        )
        .build()
        .unwrap();
    let mut app = SimulationApp::new(&launch_config).unwrap();
    let mut context = omni::usd::UsdManager::create_context_default();

    // let mut framework = carb::Framework::get();
    // framework.as_mut().loadPlugins(
    //     &carb::PluginLoadingDesc::builder()
    //         .add_loaded_file_wildcard("omni.physx.plugin")
    //         .add_search_path(&format!(
    //             "{}/extsPhysics/omni.physx-105.1.9-5.1/bin",
    //             isaac_sim::isaac_sim_path().display()
    //         ))
    //         .build(),
    // );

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

    let default_prim = stage.as_mut().GetDefaultPrim().within_box();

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

        let mut prim_peg = stage
            .as_deref_mut()
            .DefinePrim(
                &prim_path
                    .AppendPath(&pxr::SdfPath::try_from("peg").unwrap())
                    .within_box(),
                &type_name,
            )
            .within_box();
        let prim_hole = stage
            .as_deref_mut()
            .DefinePrim(
                &prim_path
                    .AppendPath(&pxr::SdfPath::try_from("hole").unwrap())
                    .within_box(),
                &type_name,
            )
            .within_box();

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
        let is_success = prim_peg.as_mut().ApplyAPI(pxr::TfType::FindByName(
            &"UsdPhysicsRigidBodyAPI".into_cpp(),
        ));
        assert!(is_success);
        // let is_success = prim_peg.as_mut().ApplyAPI(pxr::TfType::FindByName(
        //     &"PhysxSchemaPhysxRigidBodyAPI".into_cpp(),
        // ));
        // assert!(is_success);

        // Add mass API for peg
        let is_success = prim_peg
            .as_mut()
            .ApplyAPI(pxr::TfType::FindByName(&"UsdPhysicsMassAPI".into_cpp()));
        assert!(is_success);

        // Add collision APIs for peg
        let is_success = prim_peg_mesh.as_mut().ApplyAPI(pxr::TfType::FindByName(
            &"UsdPhysicsCollisionAPI".into_cpp(),
        ));
        assert!(is_success);
        // let is_success = prim_peg_mesh.as_mut().ApplyAPI(pxr::TfType::FindByName(
        //     &"PhysxSchemaPhysxCollisionAPI".into_cpp(),
        // ));
        // assert!(is_success);
        // let is_success = prim_peg_mesh.as_mut().ApplyAPI(pxr::TfType::FindByName(
        //     &"PhysxSchemaPhysxTriangleMeshCollisionAPI".into_cpp(),
        // ));
        // assert!(is_success);
        // let is_success = prim_peg_mesh.as_mut().ApplyAPI(pxr::TfType::FindByName(
        //     &"UsdPhysicsMeshCollisionAPI".into_cpp(),
        // ));
        // assert!(is_success);

        // Add collision APIs for hole
        let is_success = prim_hole_mesh.as_mut().ApplyAPI(pxr::TfType::FindByName(
            &"UsdPhysicsCollisionAPI".into_cpp(),
        ));
        assert!(is_success);
        // let is_success = prim_hole_mesh.as_mut().ApplyAPI(pxr::TfType::FindByName(
        //     &"PhysxSchemaPhysxCollisionAPI".into_cpp(),
        // ));
        // assert!(is_success);
        // let is_success = prim_hole_mesh.as_mut().ApplyAPI(pxr::TfType::FindByName(
        //     &"PhysxSchemaPhysxTriangleMeshCollisionAPI".into_cpp(),
        // ));
        // assert!(is_success);
        // let is_success = prim_hole_mesh.as_mut().ApplyAPI(pxr::TfType::FindByName(
        //     &"UsdPhysicsMeshCollisionAPI".into_cpp(),
        // ));
        assert!(is_success);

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
            (i % (MAX_ENVS as f32).sqrt() as usize) as f32 * 0.15,
            (i / (MAX_ENVS as f32).sqrt() as usize) as f32 * 0.15,
            0.0,
        )
        .within_box();
        translation.as_mut().set_vec3f(&new_pos);
    }

    let mut counter = 0;
    while app.is_running() {
        // Update the app
        app.update();

        if RENEW_ENVS {
            counter += 1;
            if counter % 1 == 0 {
                // let n_envs_to_reset = rand::random::<usize>() % usize::max(1, MAX_ENVS / 10);
                let n_envs_to_reset = 1;
                let envs_to_reset = (0..n_envs_to_reset)
                    .map(|_| rand::random::<usize>() % MAX_ENVS)
                    .collect::<Vec<_>>();

                for i in envs_to_reset {
                    let prim_path = default_prim
                        .GetPath()
                        .within_box()
                        .AppendPath(
                            &pxr::SdfPath::try_from(format!("module_peg_in_hole_{i}").as_str())
                                .unwrap(),
                        )
                        .within_box();

                    stage.as_deref_mut().RemovePrim(&prim_path);

                    let type_name = pxr::TfToken::try_from("Xform").unwrap();
                    let prim = stage
                        .as_deref_mut()
                        .DefinePrim(&prim_path, &type_name)
                        .within_box();

                    let mut prim_peg = stage
                        .as_deref_mut()
                        .DefinePrim(
                            &prim_path
                                .AppendPath(&pxr::SdfPath::try_from("peg").unwrap())
                                .within_box(),
                            &type_name,
                        )
                        .within_box();
                    let prim_hole = stage
                        .as_deref_mut()
                        .DefinePrim(
                            &prim_path
                                .AppendPath(&pxr::SdfPath::try_from("hole").unwrap())
                                .within_box(),
                            &type_name,
                        )
                        .within_box();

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
                    let is_success = prim_peg.as_mut().ApplyAPI(pxr::TfType::FindByName(
                        &"UsdPhysicsRigidBodyAPI".into_cpp(),
                    ));
                    assert!(is_success);

                    // Add mass API for peg
                    let is_success = prim_peg
                        .as_mut()
                        .ApplyAPI(pxr::TfType::FindByName(&"UsdPhysicsMassAPI".into_cpp()));
                    assert!(is_success);

                    // Add collision APIs for peg
                    let is_success = prim_peg_mesh.as_mut().ApplyAPI(pxr::TfType::FindByName(
                        &"UsdPhysicsCollisionAPI".into_cpp(),
                    ));
                    assert!(is_success);

                    // Add collision APIs for hole
                    let is_success = prim_hole_mesh.as_mut().ApplyAPI(pxr::TfType::FindByName(
                        &"UsdPhysicsCollisionAPI".into_cpp(),
                    ));
                    assert!(is_success);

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
                        (i % (MAX_ENVS as f32).sqrt() as usize) as f32 * 0.15,
                        (i / (MAX_ENVS as f32).sqrt() as usize) as f32 * 0.15,
                        0.0,
                    )
                    .within_box();
                    translation.as_mut().set_vec3f(&new_pos);
                }
            }
        }

        // // Print all prims in the stage
        // let mut primrange = pxr::UsdPrimRange::AllPrims(
        //     &stage
        //         .as_deref_mut()
        //         .GetPrimAtPath(&default_prim.GetPath().within_box())
        //         .within_box(),
        // )
        // .within_box();
        // println!("\n");
        // for prim in primrange.as_mut().iter() {
        //     println!(
        //         "Prim: {:?} ({:?})",
        //         unsafe {
        //             std::ffi::CStr::from_ptr(prim.GetPath().within_box().GetText())
        //                 .to_str()
        //                 .unwrap()
        //         },
        //         unsafe {
        //             std::ffi::CStr::from_ptr(prim.GetTypeName().GetText())
        //                 .to_str()
        //                 .unwrap()
        //         }
        //     );
        // }
    }
}
