// //! Run isaac_sim app.

fn main() {
    let blend_project = blr::BlendProject::empty().unwrap();

    println!("Finished successfully");
}

// use autocxx::WithinBox;
// use isaac_sim::*;
// use omniverse::pxr;

// fn main() {
//     // Launch the simulation app
//     let launch_config = omni::kit::AppDesc::builder()
//         .experience(std::path::Path::new(
//             concat!(env!("CARGO_MANIFEST_DIR"), "/apps/omni.simforge.kit"),
//             // &carb_app_path().join("apps").join("omni.app.full.kit"),
//             // &isaac_sim_path().join("apps").join("omni.isaac.sim.kit"),
//         ))
//         .kit_args(
//             omni::kit::AppDesc::kit_args_builder()
//                 .headless(false)
//                 .build()
//                 .unwrap(),
//         )
//         .build()
//         .unwrap();
//     let mut app = SimulationApp::new(&launch_config).unwrap();
//     let mut context = omni::usd::UsdManager::create_context_default();

//     let blend_project = blr::BlendProject::empty().unwrap();

//     // Create a new stage
//     let is_success = context.as_mut().newStage1();
//     assert!(is_success);
//     let mut stage = context.as_mut().getStage().within_box();

//     // Create World Xform
//     context.as_mut().enableUsdLocking();
//     let prim_path = std::mem::ManuallyDrop::new(pxr::SdfPath::try_from("/World").unwrap());
//     let type_name = std::mem::ManuallyDrop::new(pxr::TfToken::try_from("Xform").unwrap());
//     let prim = stage
//         .as_deref_mut()
//         .DefinePrim(&prim_path, &type_name)
//         .within_box();
//     stage.as_deref_mut().SetDefaultPrim(&prim);
//     stage.as_deref_mut().Save();
//     context.as_mut().disableUsdLocking();

//     let mut counter: usize = 1;
//     while app.is_running() {
//         app.update();

//         context.as_mut().enableUsdLocking();
//         if counter % 20 == 0 {
//             let prim_path = std::mem::ManuallyDrop::new(
//                 pxr::SdfPath::try_from(format!("/World/cube{counter}").as_str()).unwrap(),
//             );
//             let type_name = std::mem::ManuallyDrop::new(pxr::TfToken::try_from("Cube").unwrap());
//             let _prim = stage
//                 .as_deref_mut()
//                 .DefinePrim(&prim_path, &type_name)
//                 .within_box();

//             stage.as_deref_mut().Save();
//         }

//         // Print all prims in the stage
//         {
//             let mut primrange = pxr::UsdPrimRange::AllPrims(
//                 &stage
//                     .as_deref_mut()
//                     .GetPrimAtPath(&std::mem::ManuallyDrop::new(
//                         pxr::SdfPath::try_from("/World").unwrap(),
//                     ))
//                     .within_box(),
//             )
//             .within_box();

//             println!("\n");
//             for prim in primrange.as_mut().iter() {
//                 println!(
//                     "Prim: {:?} ({:?})",
//                     // unsafe {
//                     //     std::ffi::CStr::from_ptr(prim.`)
//                     //         .to_str()
//                     //         .unwrap()
//                     // },
//                     (),
//                     unsafe {
//                         std::ffi::CStr::from_ptr(prim.GetTypeName().GetText())
//                             .to_str()
//                             .unwrap()
//                     }
//                 );
//             }
//         }

//         context.as_mut().disableUsdLocking();

//         counter += 1;
//     }
// }
