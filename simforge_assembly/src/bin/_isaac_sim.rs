// #![allow(unused_variables)]
// use std::{
//     ffi::{CStr, CString},
//     ops::{Deref, DerefMut},
//     pin::Pin,
//     sync::Arc,
// };

// use autocxx::{cxx::SharedPtr, WithinBox};
// use isaac_sim::{isaac_sim_path, SimulationApp};
// use omniverse::{
//     carb,
//     omni::{self, timeline::Timeline},
//     pxr, ToCppString,
// };
// use pxr::{TfToken, UsdPhysicsTokensType, VtValue};
// use rand::seq::SliceRandom;

// const MAX_ENVS: usize = 10_usize.pow(2);
// const RENEW_ENVS: bool = false;

// pub struct Env {
//     pub app: SimulationApp,
//     pub stage: Pin<Box<pxr::UsdStageWeakPtr>>,
//     pub timeline: Pin<Box<Timeline>>,
// }

// impl Env {
//     pub fn new() -> Self {
//         todo!()
//     }
// }

// fn get_mesh_filepaths() -> Vec<std::path::PathBuf> {
//     let mesh_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
//         .parent()
//         .unwrap()
//         .join("assets")
//         .join("meshes");

//     std::fs::read_dir(mesh_dir)
//         .unwrap()
//         .map(|res| res.map(|e| e.path()))
//         .collect::<Result<Vec<_>, std::io::Error>>()
//         .unwrap()
// }

// fn main() {
//     // Launch the simulation app
//     let launch_config = omni::kit::AppDesc::builder()
//         .experience(std::path::Path::new(concat!(
//             env!("CARGO_MANIFEST_DIR"),
//             "/apps/omni.isaac.sim.rust.kit"
//         )))
//         .kit_args(
//             omni::kit::AppDesc::kit_args_builder()
//                 .headless(false)
//                 .ext_folder(isaac_sim_path().join("apps"))
//                 .ext_folder(isaac_sim_path().join("exts"))
//                 .ext_folder(isaac_sim_path().join("extscache"))
//                 .ext_folder(isaac_sim_path().join("extsPhysics"))
//                 .build(),
//         )
//         .build()
//         .unwrap();
//     let app = SimulationApp::new(&launch_config).unwrap();
//     let mut context = unsafe {
//         Box::into_pin(Box::from_raw(omni::usd::UsdManager::createContext(
//             &"".into_cpp(),
//         )))
//     };

//     // Create timeline
//     let timeline: SharedPtr<Timeline> = context.getTimeline();
//     let timeline: Pin<Box<omni::timeline::Timeline>> = unsafe {
//         Box::into_pin(Box::from_raw(
//             timeline.as_ref().unwrap() as *const _ as *mut _
//         ))
//     };

//     // Create a new stage if there is none yet
//     let mut stage = if pxr::UsdUtilsStageCache::Get1().IsEmpty() {
//         let is_success = context.as_mut().newStage1();
//         assert!(is_success);

//         // Create World Xform
//         let mut stage = context.as_mut().getStage().within_box();
//         let path_module = pxr::SdfPath::new1(&"/World".into_cpp()).within_box();
//         let type_name = pxr::TfToken::new3(&"Xform".into_cpp()).within_box();
//         let prim = stage
//             .as_deref_mut()
//             .DefinePrim(&path_module, &type_name)
//             .within_box();
//         stage.as_deref_mut().SetDefaultPrim(&prim);
//         stage
//     } else {
//         context.as_mut().getStage().within_box()
//     };

//     // Define physics scene
//     let default_prim = stage.as_mut().GetDefaultPrim().within_box();
//     let physics_scene_path = default_prim
//         .GetPath()
//         .within_box()
//         .AppendPath(&pxr::SdfPath::new1(&"physics".into_cpp()).within_box())
//         .within_box()
//         .AppendPath(&pxr::SdfPath::new1(&"scene".into_cpp()).within_box())
//         .within_box();
//     let physics_scene =
//         pxr::UsdPhysicsScene::Define(AsRef::as_ref(&stage), &physics_scene_path).within_box();

//     // Disable gravity
//     let attr = physics_scene
//         .CreateGravityMagnitudeAttr(&VtValue::from(0.0_f32), false)
//         .within_box();
//     attr.Set1(
//         &VtValue::from(0.0_f32),
//         pxr::UsdTimeCode::Default().within_box(),
//     );
//     let is_success = stage
//         .GetPrimAtPath(&physics_scene_path)
//         .within_box()
//         .ApplyAPI(pxr::TfType::FindByName(
//             &"PhysxSchemaPhysxSceneAPI".into_cpp(),
//         ));
//     assert!(is_success);

//     // Set time step
//     stage
//         .GetPrimAtPath(&physics_scene_path)
//         .within_box()
//         .as_mut()
//         .GetAttribute(&TfToken::new3(&"physxScene:timeStepsPerSecond".into_cpp()).within_box())
//         .within_box()
//         .Set1(
//             &VtValue::from(100_u32),
//             pxr::UsdTimeCode::Default().within_box(),
//         );

//     let mut app = app;
//     let mut stage = stage;
//     let mut timeline = timeline;
//     // ~new

//     let mesh_filepaths = get_mesh_filepaths();

//     let default_prim = stage.as_mut().GetDefaultPrim().within_box();
//     for i in 0..MAX_ENVS {
//         // Define module
//         let path_module = default_prim
//             .GetPath()
//             .within_box()
//             .AppendPath(
//                 &pxr::SdfPath::new1(&format!("module_peg_in_hole_{i}").into_cpp()).within_box(),
//             )
//             .within_box();
//         let type_name = pxr::TfToken::new3(&"Xform".into_cpp()).within_box();
//         let prim = stage
//             .as_deref_mut()
//             .DefinePrim(&path_module, &type_name)
//             .within_box();

//         // Define holes
//         let path_hole = path_module
//             .AppendPath(&pxr::SdfPath::new1(&"hole".into_cpp()).within_box())
//             .within_box();
//         let prim_hole = stage
//             .as_deref_mut()
//             .DefinePrim(&path_hole, &type_name)
//             .within_box();

//         // Define pegs
//         let path_peg = path_module
//             .AppendPath(&pxr::SdfPath::new1(&"peg".into_cpp()).within_box())
//             .within_box();
//         let mut prim_peg = stage
//             .as_deref_mut()
//             .DefinePrim(&path_peg, &type_name)
//             .within_box();

//         // Define a collision group for the current module
//         let cgroup_path = default_prim
//             .GetPath()
//             .within_box()
//             .AppendPath(&pxr::SdfPath::new1(&"physics".into_cpp()).within_box())
//             .within_box()
//             .AppendPath(&pxr::SdfPath::new1(&"collision_groups".into_cpp()).within_box())
//             .within_box()
//             .AppendPath(&pxr::SdfPath::new1(&format!("group_{i}").into_cpp()).within_box())
//             .within_box();
//         let collision_group =
//             pxr::UsdPhysicsCollisionGroup::Define(AsRef::as_ref(&stage), &cgroup_path).within_box();
//         // Include the module
//         let mut colliders: std::pin::Pin<Box<pxr::UsdCollectionAPI>> =
//             collision_group.GetCollidersCollectionAPI().within_box();
//         let mut includes_rel = colliders.as_mut().CreateIncludesRel().within_box();
//         includes_rel.as_mut().AddTarget(
//             &path_module,
//             pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
//         );
//         let mut filtered_rel = collision_group.CreateFilteredGroupsRel().within_box();
//         // Filter collisions with all other modules
//         for j in 0..MAX_ENVS {
//             if i == j {
//                 continue;
//             }

//             let cgroup_path = default_prim
//                 .GetPath()
//                 .within_box()
//                 .AppendPath(&pxr::SdfPath::new1(&"physics".into_cpp()).within_box())
//                 .within_box()
//                 .AppendPath(&pxr::SdfPath::new1(&"collision_groups".into_cpp()).within_box())
//                 .within_box()
//                 .AppendPath(&pxr::SdfPath::new1(&format!("group_{j}").into_cpp()).within_box())
//                 .within_box();

//             filtered_rel.as_mut().AddTarget(
//                 &cgroup_path,
//                 pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
//             );
//         }

//         // Select a random mesh
//         let mesh_path = mesh_filepaths.choose(&mut rand::thread_rng()).unwrap();

//         // Create and add a (mesh) reference for the hole
//         let reference_hole = pxr::SdfReference::new(
//             &mesh_path.to_string_lossy().into_cpp(),
//             &pxr::SdfPath::new1(&"/module/hole".into_cpp()).within_box(),
//             &pxr::SdfLayerOffset::new(0.0, 1.0).within_box(),
//             &pxr::VtDictionary::new(),
//         )
//         .within_box();
//         prim_hole
//             .GetReferences()
//             .within_box()
//             .as_mut()
//             .AddReference(
//                 &reference_hole,
//                 pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
//             );
//         let prim_hole_mesh = prim_hole
//             .GetChild(&pxr::TfToken::new3(&"hole_mesh".into_cpp()).within_box())
//             .within_box();

//         // Create and add a (mesh) reference for the peg
//         let reference_peg = pxr::SdfReference::new(
//             &mesh_path.to_string_lossy().into_cpp(),
//             &pxr::SdfPath::new1(&"/module/peg".into_cpp()).within_box(),
//             &pxr::SdfLayerOffset::new(0.0, 1.0).within_box(),
//             &pxr::VtDictionary::new(),
//         )
//         .within_box();
//         prim_peg.GetReferences().within_box().as_mut().AddReference(
//             &reference_peg,
//             pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
//         );
//         let prim_peg_mesh = prim_peg
//             .GetChild(&pxr::TfToken::new3(&"peg_mesh".into_cpp()).within_box())
//             .within_box();

//         // Add collision APIs for hole
//         let hole_collision_api = pxr::UsdPhysicsCollisionAPI::Apply(&prim_hole).within_box();

//         // Add collision APIs for peg
//         let peg_collision_api = pxr::UsdPhysicsCollisionAPI::Apply(&prim_peg).within_box();
//         let mut peg_mesh_collision_api =
//             pxr::UsdPhysicsMeshCollisionAPI::Apply(&prim_peg).within_box();
//         let attr = peg_mesh_collision_api
//             .as_mut()
//             .CreateApproximationAttr(
//                 &VtValue::from(TfToken::new3(&"sdf".into_cpp()).within_box().deref()),
//                 false,
//             )
//             .within_box();
//         // Set and configure SDF collider approximator
//         let mut attr = peg_mesh_collision_api
//             .as_mut()
//             .GetApproximationAttr()
//             .within_box();
//         attr.as_mut().Set1(
//             &VtValue::from(TfToken::new3(&"sdf".into_cpp()).within_box().deref()),
//             pxr::UsdTimeCode::Default().within_box(),
//         );
//         let is_success = prim_peg.as_mut().ApplyAPI(pxr::TfType::FindByName(
//             &"PhysxSchemaPhysxSDFMeshCollisionAPI".into_cpp(),
//         ));
//         assert!(is_success);
//         prim_peg
//             .as_mut()
//             .GetAttribute(
//                 &TfToken::new3(&"physxSDFMeshCollision:sdfResolution".into_cpp()).within_box(),
//             )
//             .within_box()
//             .Set1(
//                 &VtValue::from(32_i32),
//                 pxr::UsdTimeCode::Default().within_box(),
//             );

//         // Add rigid body APIs for the peg
//         let peg_rigid_body_api = pxr::UsdPhysicsRigidBodyAPI::Apply(&prim_peg).within_box();
//         let is_success = prim_peg.as_mut().ApplyAPI(pxr::TfType::FindByName(
//             &"PhysxSchemaPhysxRigidBodyAPI".into_cpp(),
//         ));
//         assert!(is_success);

//         // Disable all damping and sleep/stabilization for the peg
//         prim_peg
//             .as_mut()
//             .GetAttribute(&TfToken::new3(&"physxRigidBody:linearDamping".into_cpp()).within_box())
//             .within_box()
//             .Set1(
//                 &VtValue::from(0.0_f32),
//                 pxr::UsdTimeCode::Default().within_box(),
//             );
//         prim_peg
//             .as_mut()
//             .GetAttribute(&TfToken::new3(&"physxRigidBody:angularDamping".into_cpp()).within_box())
//             .within_box()
//             .Set1(
//                 &VtValue::from(0.0_f32),
//                 pxr::UsdTimeCode::Default().within_box(),
//             );
//         prim_peg
//             .as_mut()
//             .GetAttribute(&TfToken::new3(&"physxRigidBody:sleepThreshold".into_cpp()).within_box())
//             .within_box()
//             .Set1(
//                 &VtValue::from(0.0_f32),
//                 pxr::UsdTimeCode::Default().within_box(),
//             );
//         prim_peg
//             .as_mut()
//             .GetAttribute(
//                 &TfToken::new3(&"physxRigidBody:stabilizationThreshold".into_cpp()).within_box(),
//             )
//             .within_box()
//             .Set1(
//                 &VtValue::from(0.0_f32),
//                 pxr::UsdTimeCode::Default().within_box(),
//             );

//         // // Add mass APIs for peg
//         // let peg_mass_api = pxr::UsdPhysicsMassAPI::Apply(&prim_peg).within_box();

//         // Transform peg above the hole
//         let empty_tftoken = pxr::TfToken::new().within_box();
//         let peg_xform = pxr::UsdGeomXformable::new(&prim_peg).within_box();
//         let mut translation = peg_xform
//             .AddTranslateOp(
//                 pxr::UsdGeomXformOp_Precision::PrecisionFloat,
//                 &empty_tftoken,
//                 false,
//             )
//             .within_box();
//         let new_pos = pxr::GfVec3f::new2(
//             (rand::random::<f32>() - 0.5) * 0.1,
//             (rand::random::<f32>() - 0.5) * 0.1,
//             0.02,
//         )
//         .within_box();
//         let res = translation.as_mut().set_vec3f(&new_pos);
//         assert!(res);

//         // Transform the peg-in-hole module into its position within a grid (similar to what cloner does)
//         let empty_tftoken = pxr::TfToken::new().within_box();
//         let prim_xform = pxr::UsdGeomXformable::new(&prim).within_box();
//         let mut translation = prim_xform
//             .AddTranslateOp(
//                 pxr::UsdGeomXformOp_Precision::PrecisionFloat,
//                 &empty_tftoken,
//                 false,
//             )
//             .within_box();
//         let new_pos = pxr::GfVec3f::new2(
//             (i % (MAX_ENVS as f32).sqrt() as usize) as f32 * 0.25,
//             (i / (MAX_ENVS as f32).sqrt() as usize) as f32 * 0.25,
//             0.0,
//         )
//         .within_box();
//         let res = translation.as_mut().set_vec3f(&new_pos);
//         assert!(res);

//         fn add_joint(
//             stage: &Pin<Box<pxr::UsdStageWeakPtr>>,
//             path_module: &Pin<Box<pxr::SdfPath>>,
//             path_peg: &Pin<Box<pxr::SdfPath>>,
//         ) {
//             // Create a 6D joint from the module to the peg (to control the motion of the peg)
//             let path_joint = path_peg
//                 .AppendPath(&pxr::SdfPath::new1(&"joint".into_cpp()).within_box())
//                 .within_box();
//             let mut joint =
//                 pxr::UsdPhysicsJoint::Define(AsRef::as_ref(&stage), &path_joint).within_box();
//             joint.as_mut().CreateBody0Rel().within_box().AddTarget(
//                 &path_module,
//                 pxr::UsdListPosition::UsdListPositionFrontOfPrependList,
//             );
//             joint.as_mut().CreateBody1Rel().within_box().AddTarget(
//                 &path_peg,
//                 pxr::UsdListPosition::UsdListPositionFrontOfPrependList,
//             );
//             // Enable collisions between the peg and the module (joint has collisions disabled by default)
//             joint
//                 .CreateCollisionEnabledAttr(&VtValue::from(true), false)
//                 .within_box()
//                 .Set1(
//                     &VtValue::from(true),
//                     pxr::UsdTimeCode::Default().within_box(),
//                 );

//             // Add drive APIs for the joint
//             ["transX", "transY", "transZ", "rotX", "rotY", "rotZ"]
//                 .iter()
//                 .for_each(|axis| {
//                     let drive = pxr::UsdPhysicsDriveAPI::Apply(
//                         &stage.GetPrimAtPath(&path_joint).within_box(),
//                         &pxr::TfToken::new3(&axis.into_cpp()).within_box(),
//                     )
//                     .within_box();

//                     // Set the type of the drive
//                     let drive_type = "acceleration"; // "effort"
//                     drive
//                         .CreateTypeAttr(
//                             &pxr::VtValue::from(
//                                 pxr::TfToken::new3(&drive_type.into_cpp())
//                                     .within_box()
//                                     .deref(),
//                             ),
//                             false,
//                         )
//                         .within_box()
//                         .Set1(
//                             &pxr::VtValue::from(
//                                 pxr::TfToken::new3(&drive_type.into_cpp())
//                                     .within_box()
//                                     .deref(),
//                             ),
//                             pxr::UsdTimeCode::Default().within_box(),
//                         );

//                     // Set the damping of the drive
//                     let damping = pxr::VtValue::from(4.0_f32);
//                     drive
//                         .CreateDampingAttr(&damping, false)
//                         .within_box()
//                         .Set1(&damping, pxr::UsdTimeCode::Default().within_box());

//                     // Create target velocity interface
//                     drive
//                         .CreateTargetVelocityAttr(&pxr::VtValue::from(0.0_f32), false)
//                         .within_box();
//                 });
//         }

//         add_joint(&stage, &path_module, &path_peg);
//     }

//     // Print all prims in the stage
//     {
//         let mut primrange = pxr::UsdPrimRange::AllPrims(
//             &stage
//                 .as_deref_mut()
//                 .GetPrimAtPath(&default_prim.GetPath().within_box())
//                 .within_box(),
//         )
//         .within_box();
//         println!("\n");
//         for prim in primrange.as_mut().iter() {
//             println!(
//                 "Prim: {} [{}]",
//                 prim.GetPath().within_box(),
//                 prim.GetTypeName(),
//             );
//         }
//     }

//     // TODO: Fix these
//     timeline.as_mut().setStartTime(0.0);
//     timeline.as_mut().setEndTime(100000.0);
//     timeline.as_mut().setTimeCodesPerSecond(100.0);
//     timeline.as_mut().setTargetFramerate(100.0);
//     // timeline.as_mut().setPlayEveryFrame(false);
//     // timeline.as_mut().setPrerolling(false);

//     let timecode_0 = timeline.timeToTimeCode(0.0);
//     let timecode_t = timeline.timeToTimeCode(100000.0);
//     timeline.as_mut().play(timecode_0, timecode_t, false);

//     let mut settings = carb::settings::ISettings::tryAcquireExistingInterface().unwrap();
//     let play_sim_setting_name = std::ffi::CString::new("/app/player/playSimulations").unwrap();

//     let mut counter = 1;
//     while app.is_running() {
//         // // Update the app
//         // unsafe {
//         //     settings.as_mut().setInt(play_sim_setting_name.as_ptr(), 0);
//         // };
//         app.update();
//         // unsafe {
//         //     settings.as_mut().setInt(play_sim_setting_name.as_ptr(), 1);
//         // };

//         // Update only if the app is running
//         if timeline.isStopped() {
//             counter = 1;
//         }
//         if !timeline.isPlaying() {
//             continue;
//         }

//         // Apply random velocity to the pegs
//         println!(
//             "{counter} | {} ({} -> {}) | {}, {}",
//             timeline.getCurrentTime(),
//             timeline.getStartTime(),
//             timeline.getEndTime(),
//             timeline.getTicksPerSecond(),
//             timeline.getTargetFramerate(),
//         );
//         if counter % 10 == 0 {
//             for i in 0..MAX_ENVS {
//                 let path_module = default_prim
//                     .GetPath()
//                     .within_box()
//                     .AppendPath(
//                         &pxr::SdfPath::new1(&format!("module_peg_in_hole_{i}").into_cpp())
//                             .within_box(),
//                     )
//                     .within_box();
//                 let path_peg = path_module
//                     .AppendPath(&pxr::SdfPath::new1(&"peg".into_cpp()).within_box())
//                     .within_box();
//                 let mut prim_peg = stage.as_deref_mut().GetPrimAtPath(&path_peg).within_box();

//                 let path_joint = path_peg
//                     .AppendPath(&pxr::SdfPath::new1(&"joint".into_cpp()).within_box())
//                     .within_box();
//                 for axis in ["transX", "transY", "transZ", "rotX", "rotY", "rotZ"] {
//                     let mut tx = pxr::UsdPhysicsDriveAPI::Get1(
//                         &stage.GetPrimAtPath(&path_joint).within_box(),
//                         &pxr::TfToken::new3(&axis.into_cpp()).within_box(),
//                     )
//                     .within_box();

//                     let val: f32 = if axis.contains("trans") {
//                         rand::random()
//                     } else {
//                         rand::random::<f32>() * 360.0
//                     };
//                     let sign = if rand::random::<bool>() { 1.0 } else { -1.0 };

//                     tx.CreateTargetVelocityAttr(&pxr::VtValue::from(1.0_f32), false)
//                         .within_box()
//                         .Set1(
//                             &pxr::VtValue::from(sign * val),
//                             pxr::UsdTimeCode::Default().within_box(),
//                         );
//                 }

//                 // sign *= -1.0;

//                 //         // let mut peg_rigid_body_api =
//                 //         //     pxr::UsdPhysicsRigidBodyAPI::Apply(&prim_peg).within_box();
//                 //         // let mut attr = peg_rigid_body_api.as_mut().GetVelocityAttr().within_box();
//                 //         // let bb_vt = VtValue::from([
//                 //         //     (rand::random::<f32>() - 0.5) * 0.0,
//                 //         //     (rand::random::<f32>() - 0.5) * 0.0,
//                 //         //     (rand::random::<f32>() - 0.5) * 0.0,
//                 //         // ]);
//                 //         // attr.as_mut()
//                 //         //     .Set1(&bb_vt, pxr::UsdTimeCode::Default().within_box());

//                 //         // let mut attr = peg_rigid_body_api
//                 //         //     .as_mut()
//                 //         //     .GetAngularVelocityAttr()
//                 //         //     .within_box();
//                 //         // let bb_va = VtValue::from([
//                 //         //     (rand::random::<f32>() - 0.5) * 100.0,
//                 //         //     (rand::random::<f32>() - 0.5) * 100.0,
//                 //         //     (rand::random::<f32>() - 0.5) * 100.0,
//                 //         // ]);
//                 //         // attr.as_mut()
//                 //         //     .Set1(&bb_va, pxr::UsdTimeCode::Default().within_box());
//             }
//         }

//         // // Print all prims in the stage
//         // if counter % 1000 == 0 {
//         //     let mut primrange = pxr::UsdPrimRange::AllPrims(
//         //         &stage
//         //             .as_deref_mut()
//         //             .GetPrimAtPath(&default_prim.GetPath().within_box())
//         //             .within_box(),
//         //     )
//         //     .within_box();
//         //     println!("\n");
//         //     for prim in primrange.as_mut().iter() {
//         //         println!(
//         //             "Prim: {} [{}]",
//         //             prim.GetPath().within_box(),
//         //             prim.GetTypeName(),
//         //         );
//         //     }
//         // }
//         counter += 1;
//     }
// }

fn main() {}
