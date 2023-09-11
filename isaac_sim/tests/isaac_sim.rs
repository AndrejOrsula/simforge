//! Run isaac_sim tests.

#[cfg(test)]
mod tests {
    use autocxx::{cxx::let_cxx_string, prelude::UniquePtr, WithinBox};
    use isaac_sim::prelude::*;
    use omniverse::pxr::{self, UsdStage};
    use std::{
        mem::ManuallyDrop,
        ops::{Deref, DerefMut},
        pin::Pin,
        sync::Arc,
    };

    pub fn findNextNoneExisitingNodePath(
        stage: UniquePtr<pxr::UsdStagePtr>,
        path: &str,
        prependDefaultPrimPath: bool,
    ) -> String {
        let dupSuffix: u32 = 2;

        let mut newPrimPath: String;
        let mut oldPrim: pxr::UsdPrim;

        // Do not support dot in the path
        let mut path = path.replace(".", "_");

        // TODO
        // // Do not support Prim names begin with a number in any part of the path
        // // Add a "_" in front of any section that starts with number. e.g. /1foo/2bar/baz -> /_1foor/_2bar/baz
        // static const std::regex kNodeNameStartsWithNumber(
        // "(\\/)([0-9])", std::regex_constants::icase | std::regex_constants::optimize);
        // path = std::regex_replace(path, kNodeNameStartsWithNumber, "/_$2");

        // let has_default_prim = pxr::UsdStage::HasDefaultPrim(stage.as_ref().unwrap()).within_box();
        // if prependDefaultPrimPath && stage.HasDefaultPrim() {
        // let default_prim = stage.GetDefaultPrim().within_box();
        // path = format!(
        //     "{}{}",
        //     default_prim.get_path().GetString().to_str().unwrap(),
        //     path
        // );
        // }

        let oldPrimTestPath = path.clone();

        // TODO
        // Find out if the path already has a dup suffix number
        // static const std::regex kNodeNameEndsWithUnderscoreNumber(
        // "(_)([0-9]+)$", std::regex_constants::icase | std::regex_constants::optimize);
        // std::smatch m;
        // if (std::regex_search(path, m, kNodeNameEndsWithUnderscoreNumber))
        // {
        // std::string dupSuffixStr = m[m.size() - 1];
        // dupSuffix = std::strtoul(dupSuffixStr.c_str(), nullptr, 0);
        // path = m.prefix();
        // }

        // for (;;)
        // {
        // // If the node already exists, append a "_n" to the end
        // oldPrim = stage->GetPrimAtPath(pxr::SdfPath(oldPrimTestPath));
        // if (oldPrim.IsValid())
        // {
        // oldPrimTestPath = std::string(path) + "_" + std::to_string(dupSuffix++);
        // }
        // else
        // {
        // newPrimPath = oldPrimTestPath;
        // break;
        // }
        // }
        // return newPrimPath;

        // todo!()
        path
    }

    // pub fn create_prim() -> Pin<Box<pxr::UsdPrim>> {
    //     let mut context = omni::usd::UsdContext::get_context("");
    //     let mut stage = context.getStage();
    //     // let mut stage: Pin<Box<pxr::UsdStage>> =
    //     //     unsafe { Box::into_pin(Box::from_raw(std::mem::transmute(stage.into_raw()))) };

    //     let mut stage = unsafe { Box::into_pin(Box::from_raw(stage.into_raw())) };

    //     // let prim_path = findNextNoneExisitingNodePath(&mut stage, "test", true);
    //     // let prim_path = pxr::SdfPath::try_from(prim_path.as_str()).unwrap();

    //     // let prim_path_string =
    //     //     findNextNoneExisitingNodePath(unsafe { std::mem::transmute(stage) }, "test", true);

    //     // let_cxx_string!(prim_path_str = prim_path_string);
    //     // let mut prim_path_str = ManuallyDrop::new(prim_path_str);
    //     // let prim_path = pxr::SdfPath::new1(&prim_path_str).within_box();

    //     // let_cxx_string!(prim_type_str = "Xform");
    //     // let mut prim_type_str = ManuallyDrop::new(prim_type_str);
    //     // let prim_type = pxr::TfToken::new3(&prim_type_str).within_box();

    //     // let prim = stage
    //     //     .as_mut()
    //     //     .unwrap()
    //     //     .as_mut()
    //     //     .DefinePrim(&prim_path, &prim_type);

    //     // unsafe { ManuallyDrop::drop(&mut prim_path_str) };
    //     // unsafe { ManuallyDrop::drop(&mut prim_type_str) };

    //     stage.prim.within_box()
    // }

    #[test]
    fn sim_app() {
        let launch_config = omni::kit::AppDesc::builder()
            .experience(std::path::Path::new(
                "apps/omni.simforge.kit",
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

        let is_stage_created = app.create_new_stage();
        assert!(is_stage_created);

        app.update();

        // {
        //     let mut context = std::mem::ManuallyDrop::new(omni::usd::UsdContext::get_context(""));
        //     let stage = context.as_mut().get_stage();

        //     let prim_path = pxr::SdfPath::try_from(format!("/World").as_str()).unwrap();
        //     let prim_type = pxr::TfToken::try_from("Xform").unwrap();

        //     let _prim = stage.define_prim(&prim_path, &prim_type).unwrap();
        // }
        // Print all prims in the stage
        {
            let mut stage = app.get_stage();

            let has_default_prim = stage.as_mut().HasDefaultPrim();
            println!("Has default prim: {}", has_default_prim);

            let mut root_layer = stage.as_mut().GetRootLayer();

            // let prim_path = findNextNoneExisitingNodePath(&mut stage, "test", true);
            // let prim_path = pxr::SdfPath::try_from(prim_path.as_str()).unwrap();

            // let prim_path_string =
            //     findNextNoneExisitingNodePath(unsafe { std::mem::transmute(&stage) }, "test", true);

            // let mut default_prim = stage.GetDefaultPrim().within_box();
            // assert!(default_prim.as_mut().IsDefined());

            let prim_path_string = "/world";

            let_cxx_string!(prim_path_str = prim_path_string);
            let mut prim_path_str = ManuallyDrop::new(prim_path_str);
            let prim_path = pxr::SdfPath::new1(&prim_path_str).within_box();

            let_cxx_string!(prim_type_str = "Xform");
            let mut prim_type_str = ManuallyDrop::new(prim_type_str);
            let prim_type = pxr::TfToken::new3(&prim_type_str).within_box();
            stage.define_prim(&prim_path, &prim_type);
        }

        while app.is_running() {
            app.update();

            // Print all prims in the stage
            {
                let stage = app.get_stage();

                let mut primrange = pxr::UsdPrimRange::Stage(
                    &stage,
                    &pxr::Usd_PrimFlagsPredicate::new().within_box(),
                )
                .within_box();

                println!("\n");
                for prim in primrange.as_mut().iter() {
                    // let prim_path = prim.get_path();
                    let prim_type = prim.GetTypeName();
                    println!("Prim type: {:?}", unsafe {
                        std::ffi::CStr::from_ptr(prim_type.GetText())
                            .to_str()
                            .unwrap()
                    });
                }
            }
        }
    }
}
