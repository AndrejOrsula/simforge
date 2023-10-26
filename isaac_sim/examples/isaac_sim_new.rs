//! Run isaac_sim app.

use autocxx::{cxx::let_cxx_string, prelude::UniquePtr, WithinBox};
use isaac_sim::*;
use omniverse::pxr::{self, UsdStage};
use openusd::{make_string, pxr::Usd_PrimFlagsPredicate, ToCppString};

fn main() {
    // Launch the simulation app
    let launch_config = omni::kit::AppDesc::builder()
        .experience(std::path::Path::new(
            concat!(env!("CARGO_MANIFEST_DIR"), "/apps/omni.simforge.kit"),
            // &carb_app_path().join("apps").join("omni.app.full.kit"),
            // &isaac_sim_path().join("apps").join("omni.isaac.sim.kit"),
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

    // Create a new stage if there is none yet
    let mut stage = if pxr::UsdUtilsStageCache::get().IsEmpty() {
        let is_success = context.as_mut().newStage1();
        assert!(is_success);

        // Create World Xform
        let mut stage = context.as_mut().getStage().within_box();
        // context.as_mut().enableUsdLocking();
        let prim_path = pxr::SdfPath::try_from("/World").unwrap();
        let type_name = pxr::TfToken::try_from("Xform").unwrap();
        let prim = stage
            .as_deref_mut()
            .DefinePrim(&prim_path, &type_name)
            .within_box();
        stage.as_deref_mut().SetDefaultPrim(&prim);
        // context.as_mut().disableUsdLocking();
        stage
    } else {
        context.as_mut().getStage().within_box()
    };

    let default_prim = stage.as_mut().GetDefaultPrim().within_box();

    let mut counter: usize = 1;
    while app.is_running() {
        app.update();

        // context.as_mut().enableUsdLocking();
        if counter % 20 == 0 {
            let prim_path = default_prim
                .GetPath()
                .within_box()
                .AppendPath(&pxr::SdfPath::try_from(format!("cube{counter}").as_str()).unwrap())
                .within_box();
            let type_name = pxr::TfToken::try_from("Xform").unwrap();
            let mut prim = stage
                .as_deref_mut()
                .DefinePrim(&prim_path, &type_name)
                .within_box();

            // let_cxx_string!(prim_type_str = "data/input/suzanne.usda");
            let mut reference = pxr::SdfReference::new(
                &make_string("data/input/suzanne.usda"),
                &default_prim
                    .GetPath()
                    .within_box()
                    .AppendPath(&pxr::SdfPath::try_from(format!("cube{counter}").as_str()).unwrap())
                    .within_box(),
                &pxr::SdfLayerOffset::new(0.0, 0.0).within_box(),
                &pxr::VtDictionary::new(),
            )
            .within_box();
            prim.GetReferences().within_box().as_mut().AddReference(
                &reference,
                pxr::UsdListPosition::UsdListPositionFrontOfAppendList,
            );

            // stage.as_deref_mut().Save();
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

        // context.as_mut().disableUsdLocking();

        counter += 1;
    }
}
