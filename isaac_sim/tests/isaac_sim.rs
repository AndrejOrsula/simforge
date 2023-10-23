//! Run isaac_sim tests.

#[cfg(test)]
mod tests {
    use autocxx::{cxx::let_cxx_string, prelude::UniquePtr, WithinBox};
    use isaac_sim::prelude::*;
    // use moveit::DerefMove;
    use omniverse::pxr::{self, UsdStage};
    use openusd_sys::{make_string, pxr::Usd_PrimFlagsPredicate, ToCppString};
    use std::{
        mem::{transmute, ManuallyDrop},
        ops::{Deref, DerefMut},
        pin::Pin,
        sync::Arc,
    };

    // pub fn findNextNoneExisitingNodePath(
    //     stage: UniquePtr<pxr::UsdStagePtr>,
    //     path: &str,
    //     prependDefaultPrimPath: bool,
    // ) -> String {
    //     let dupSuffix: u32 = 2;

    //     let mut newPrimPath: String;
    //     let mut oldPrim: pxr::UsdPrim;

    //     // Do not support dot in the path
    //     let mut path = path.replace(".", "_");

    //     // TODO
    //     // // Do not support Prim names begin with a number in any part of the path
    //     // // Add a "_" in front of any section that starts with number. e.g. /1foo/2bar/baz -> /_1foor/_2bar/baz
    //     // static const std::regex kNodeNameStartsWithNumber(
    //     // "(\\/)([0-9])", std::regex_constants::icase | std::regex_constants::optimize);
    //     // path = std::regex_replace(path, kNodeNameStartsWithNumber, "/_$2");

    //     // let has_default_prim = pxr::UsdStage::HasDefaultPrim(stage.as_ref().unwrap()).within_box();
    //     // if prependDefaultPrimPath && stage.HasDefaultPrim() {
    //     // let default_prim = stage.GetDefaultPrim().within_box();
    //     // path = format!(
    //     //     "{}{}",
    //     //     default_prim.get_path().GetString().to_str().unwrap(),
    //     //     path
    //     // );
    //     // }

    //     let oldPrimTestPath = path.clone();

    //     // TODO
    //     // Find out if the path already has a dup suffix number
    //     // static const std::regex kNodeNameEndsWithUnderscoreNumber(
    //     // "(_)([0-9]+)$", std::regex_constants::icase | std::regex_constants::optimize);
    //     // std::smatch m;
    //     // if (std::regex_search(path, m, kNodeNameEndsWithUnderscoreNumber))
    //     // {
    //     // std::string dupSuffixStr = m[m.size() - 1];
    //     // dupSuffix = std::strtoul(dupSuffixStr.c_str(), nullptr, 0);
    //     // path = m.prefix();
    //     // }

    //     // for (;;)
    //     // {
    //     // // If the node already exists, append a "_n" to the end
    //     // oldPrim = stage->GetPrimAtPath(pxr::SdfPath(oldPrimTestPath));
    //     // if (oldPrim.IsValid())
    //     // {
    //     // oldPrimTestPath = std::string(path) + "_" + std::to_string(dupSuffix++);
    //     // }
    //     // else
    //     // {
    //     // newPrimPath = oldPrimTestPath;
    //     // break;
    //     // }
    //     // }
    //     // return newPrimPath;

    //     // todo!()
    //     path
    // }

    // // pub fn create_prim() -> Pin<Box<pxr::UsdPrim>> {
    // //     let mut context = omni::usd::UsdContext::get_context("");
    // //     let mut stage = context.getStage();
    // //     // let mut stage: Pin<Box<pxr::UsdStage>> =
    // //     //     unsafe { Box::into_pin(Box::from_raw(std::mem::transmute(stage.into_raw()))) };

    // //     let mut stage = unsafe { Box::into_pin(Box::from_raw(stage.into_raw())) };

    // //     // let prim_path = findNextNoneExisitingNodePath(&mut stage, "test", true);
    // //     // let prim_path = pxr::SdfPath::try_from(prim_path.as_str()).unwrap();

    // //     // let prim_path_string =
    // //     //     findNextNoneExisitingNodePath(unsafe { std::mem::transmute(stage) }, "test", true);

    // //     // let_cxx_string!(prim_path_str = prim_path_string);
    // //     // let mut prim_path_str = ManuallyDrop::new(prim_path_str);
    // //     // let prim_path = pxr::SdfPath::new1(&prim_path_str).within_box();

    // //     // let_cxx_string!(prim_type_str = "Xform");
    // //     // let mut prim_type_str = ManuallyDrop::new(prim_type_str);
    // //     // let prim_type = pxr::TfToken::new3(&prim_type_str).within_box();

    // //     // let prim = stage
    // //     //     .as_mut()
    // //     //     .unwrap()
    // //     //     .as_mut()
    // //     //     .DefinePrim(&prim_path, &prim_type);

    // //     // unsafe { ManuallyDrop::drop(&mut prim_path_str) };
    // //     // unsafe { ManuallyDrop::drop(&mut prim_type_str) };

    // //     stage.prim.within_box()
    // // }

    #[test]
    fn sim_app() {
        let launch_config = omni::kit::AppDesc::builder()
            .experience(std::path::Path::new(
                "apps/omni.simforge.kit",
                // &carb_app_path().join("apps").join("omni.app.full.kit"),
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

        // let string = String::from("usd/test.usda");
        // let_cxx_string!(identifier = string);
        // let mut stage =
        //     pxr::UsdStage::CreateNew(&identifier, pxr::UsdStage_InitialLoadSet::LoadAll)
        //         .within_box();

        let usd_path_str = "usd/test.usda";
        let mut stage = pxr::UsdStage::CreateNew(
            &make_string(usd_path_str),
            pxr::UsdStage_InitialLoadSet::LoadAll,
        )
        .within_box();
        // let mut stage = pxr::UsdStage::Open(
        //     &make_string("home/andrej/test.usdc"),
        //     pxr::UsdStage_InitialLoadSet::LoadAll,
        // )
        // .within_box();

        let mut cache = pxr::UsdUtilsStageCache::get();
        let _usd_cache_context = ManuallyDrop::new(pxr::UsdStageCacheContext::new(&cache));
        let id = pxr::UsdStageCache::Insert(cache.as_mut(), &stage).within_box();
        stage.as_deref_mut().Save();

        {
            let mut root_layer = stage.GetRootLayer().within_box();
            let x = root_layer
                .as_deref_mut()
                .InsertSubLayerPath(&make_string("target/test.usdc"), autocxx::c_int(0));
        }

        // let mut context = omni::usd::UsdManager::get_context_from_stage_id(&id);
        let mut context = omni::usd::UsdManager::create_context_default();
        // context.as_mut().attach_stage(&id);

        let usd_path = std::ffi::CString::new("usd/test.usda")
            .unwrap()
            .into_raw();
        unsafe {
            omni::usd::UsdContext::openStage1(
                context.as_mut(),
                usd_path,
                omni::usd::UsdContextInitialLoadSet::eLoadAll,
            );
        }

        // let is_stage_created = app.create_new_stage();
        // assert!(is_stage_created);
        // let mut stage = app.get_stage();
        // let mut stage: Pin<Box<pxr::UsdStageRefPtr>> = stage.as_ref().deref().into();
        // let id = pxr::UsdStageCache::Insert(cache.as_mut(), &stage).within_box();
        // stage.save();

        // drop(stage);

        // let is_stage_created = app.create_new_stage();
        // assert!(is_stage_created);
        // let mut stage = app.get_stage();
        // let mut stage: Pin<Box<pxr::UsdStageRefPtr>> = stage.as_ref().deref().into();

        // // stage.save();

        // let mut context = omni::usd::UsdContext::get_context("");
        // let cache = pxr::UsdUtilsStageCache::get();
        // let id = cache.GetId(&stage).within_box();
        // context.as_mut().attach_stage(&id);

        // {
        // let mut context = omni::usd::UsdContext::get_context("");
        // let stage = context.as_mut().get_stage();

        //     let prim_path = pxr::SdfPath::try_from(format!("/World").as_str()).unwrap();
        //     let prim_type = pxr::TfToken::try_from("Xform").unwrap();

        //     let _prim = stage.define_prim(&prim_path, &prim_type).unwrap();
        // }

        {
            // context.as_mut().enableUsdLocking();

            // let mut stage = cache.Find(&id).within_box();
            // let mut stage = app.get_stage();

            // let context = omni::usd::UsdContext::get_context("");
            // let mut stage = context.getStage();

            let has_default_prim = stage.HasDefaultPrim();
            println!("Has default prim: {}", has_default_prim);
            // let mut root_layer = stage.GetRootLayer();
            // let default_prim = root_layer.GetDefaultPrim().within_box();
            // let is_empty = default_prim.IsEmpty();
            // println!("Default prim is empty: {}", is_empty);

            // // pxr::UsdStage::Define

            // // let prim_path = findNextNoneExisitingNodePath(&mut stage, "test", true);
            // // let prim_path = pxr::SdfPath::try_from(prim_path.as_str()).unwrap();

            // // let prim_path_string =
            // //     findNextNoneExisitingNodePath(unsafe { std::mem::transmute(&stage) }, "test", true);

            // // let mut default_prim = stage.GetDefaultPrim().within_box();
            // // assert!(default_prim.IsDefined());

            // let prim_path_string = "/World\n";
            // let_cxx_string!(prim_path_str = prim_path_string);
            // let prim_path_str = ManuallyDrop::new(prim_path_str);
            // let prim_path = pxr::SdfPath::new1(&prim_path_str).within_box();

            // let_cxx_string!(prim_type_str = "Xform");
            // // let prim_type_str = ManuallyDrop::new(prim_type_str);
            // let prim_type = pxr::TfToken::new3(&prim_type_str).within_box();

            // // let prim = stage.define_prim(&prim_path, &prim_type);

            // let prim = unsafe {
            //     pxr::UsdStage::DefinePrim(
            //         std::mem::transmute_copy(&mut stage),
            //         &prim_path,
            //         &prim_type,
            //     )
            //     .within_box()
            // };

            let prim_path = std::mem::ManuallyDrop::new(pxr::SdfPath::try_from("/World").unwrap());
            let type_name = std::mem::ManuallyDrop::new(pxr::TfToken::try_from("Xform").unwrap());
            // let prim = pxr::UsdGeomXform::Define(&stage, &prim_path).within_box();
            // let prim =
            //     pxr::UsdGeomXform::Define(unsafe { std::mem::transmute(&stage) }, &prim_path)
            //         .within_box();
            // let prim = stage.define_prim(&prim_path, &type_name);

            // stage.set_default_prim(&prim);
            // let x = stage.as_mut().deref_mut();
            // Box::into_pin(unsafe { Box::from_raw(stage.as_mut().deref_mut().deref_mut()) })
            //     .as_mut()
            //     .SetDefaultPrim(&prim);

            // let x: Pin<&mut pxr::UsdStage> =
            //     unsafe { stage.as_mut().map_unchecked_mut(|x| x.deref_mut()) };

            // let prim = unsafe { stage.as_mut().map_unchecked_mut(|x| x.deref_mut()) }
            //     .DefinePrim(&prim_path, &type_name)
            //     .within_box();
            // unsafe { stage.as_mut().map_unchecked_mut(|x| x.deref_mut()) }.SetDefaultPrim(&prim);

            let prim = stage
                .as_deref_mut()
                .DefinePrim(&prim_path, &type_name)
                .within_box();
            stage.as_deref_mut().SetDefaultPrim(&prim);

            stage.as_deref_mut().Save();

            // let s= stage.as_mut();

            // pxr::UsdStage::SetDefaultPrim(self: ::core::pin::Pin<&mut root::pxrInternal_v0_22::UsdStage>, prim);
            // pxr::UsdStage::HasDefaultPrim(self: &root::pxrInternal_v0_22::UsdStage)
            // pxr::UsdStage::SetDefaultPrim(self: ::core::pin::Pin<&mut root::pxrInternal_v0_22__pxrReserved__::UsdStage>, prim);
            // pxr::UsdStage::HasDefaultPrim(self: &root::pxrInternal_v0_22__pxrReserved__::UsdStage)

            // stage.save();

            // pxr::UsdStage::define_prim3(
            //     unsafe { std::mem::transmute(&*stage) },
            //     &prim_path,
            //     &prim_type,
            // );

            // let stage: Pin<Box<pxr::UsdStageWeakPtr>> = stage.as_ref().deref().into();
            // unsafe {
            //     pxr::UsdStage::SetDefaultPrim(std::mem::transmute(&stage), &prim);
            // }

            // let root_layer = stage.GetRootLayer();
            // let prim_path = std::mem::ManuallyDrop::new(pxr::TfToken::try_from("/World").unwrap());
            // root_layer.set_default_prim(&prim_path);

            let has_default_prim = stage.HasDefaultPrim();
            println!("AFTER: Has default prim: {}", has_default_prim);
            // let mut root_layer = stage.GetRootLayer();
            // let default_prim = root_layer.GetDefaultPrim().within_box();
            // let is_empty = default_prim.IsEmpty();
            // println!("AFTER: Default prim is empty: {}", is_empty);

            // context.as_mut().disableUsdLocking();

            // // let context = omni::usd::UsdContext::get_context("");
            // // let mut stage2 = context.getStage();
            // // let mut stage: Pin<Box<pxr::UsdStage>> = stage.into();
            // // let prim = pxr::UsdStage::DefinePrim(stage, &prim_path, &prim_type).within_box();
        }

        // let stage: Pin<Box<pxr::UsdStageWeakPtr>> = stage.as_ref().deref().into();

        let mut counter: usize = 1;
        while app.is_running() {
            app.update();

            // context.as_mut().saveStage1();

            // context.as_mut().enableUsdLocking();

            // let mut stage = cache.Find(&id).within_box();
            // let mut stage = app.get_stage();

            if counter % 20 == 0 {
                let prim_path = std::mem::ManuallyDrop::new(
                    pxr::SdfPath::try_from(format!("/World/cube{counter}").as_str()).unwrap(),
                );
                let type_name =
                    std::mem::ManuallyDrop::new(pxr::TfToken::try_from("Cube").unwrap());
                let _prim = stage
                    .as_deref_mut()
                    .DefinePrim(&prim_path, &type_name)
                    .within_box();

                stage.as_deref_mut().Save();
            }

            // let mut layer = stage.GetRootLayer();

            // Print all prims in the stage
            {
                let mut stage = app.get_stage();

                // let stage: Pin<Box<pxr::UsdStageWeakPtr>> = stage.as_ref().deref().into();

                // let mut primrange = pxr::UsdPrimRange::Stage(
                //     unsafe { std::mem::transmute(&*stage) },
                //     &pxr::Usd_PrimFlagsPredicate::new().within_box(),
                // )
                // .within_box();

                // let mut primrange = pxr::UsdPrimRange::AllPrims(
                //     &stage
                //         .as_deref_mut()
                //         .GetPrimAtPath(&std::mem::ManuallyDrop::new(
                //             pxr::SdfPath::try_from("/World").unwrap(),
                //         ))
                //         .within_box(),
                // )
                // .within_box();

                let mut primrange = pxr::UsdPrimRange::Stage(
                    // unsafe { (std::mem::transmute(&*stage)) },
                    stage.deref().into(),
                    &Usd_PrimFlagsPredicate::new().within_box(),
                )
                .within_box();

                println!("\n");
                for prim in primrange.as_mut().iter() {
                    println!(
                        "Prim: {:?} ({:?})",
                        // unsafe {
                        //     std::ffi::CStr::from_ptr(prim.`)
                        //         .to_str()
                        //         .unwrap()
                        // },
                        (),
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
}

// #[cfg(test)]
// mod tests {
//     use autocxx::{cxx::let_cxx_string, prelude::UniquePtr, WithinBox};
//     use isaac_sim::prelude::*;
//     use moveit::DerefMove;
//     use omniverse::pxr::{self, UsdStage};
//     use openusd_sys::{make_string, ToCppString};
//     use std::{
//         mem::{transmute, ManuallyDrop},
//         ops::{Deref, DerefMut},
//         pin::Pin,
//         sync::Arc,
//     };

//     // pub fn findNextNoneExisitingNodePath(
//     //     stage: UniquePtr<pxr::UsdStagePtr>,
//     //     path: &str,
//     //     prependDefaultPrimPath: bool,
//     // ) -> String {
//     //     let dupSuffix: u32 = 2;

//     //     let mut newPrimPath: String;
//     //     let mut oldPrim: pxr::UsdPrim;

//     //     // Do not support dot in the path
//     //     let mut path = path.replace(".", "_");

//     //     // TODO
//     //     // // Do not support Prim names begin with a number in any part of the path
//     //     // // Add a "_" in front of any section that starts with number. e.g. /1foo/2bar/baz -> /_1foor/_2bar/baz
//     //     // static const std::regex kNodeNameStartsWithNumber(
//     //     // "(\\/)([0-9])", std::regex_constants::icase | std::regex_constants::optimize);
//     //     // path = std::regex_replace(path, kNodeNameStartsWithNumber, "/_$2");

//     //     // let has_default_prim = pxr::UsdStage::HasDefaultPrim(stage.as_ref().unwrap()).within_box();
//     //     // if prependDefaultPrimPath && stage.HasDefaultPrim() {
//     //     // let default_prim = stage.GetDefaultPrim().within_box();
//     //     // path = format!(
//     //     //     "{}{}",
//     //     //     default_prim.get_path().GetString().to_str().unwrap(),
//     //     //     path
//     //     // );
//     //     // }

//     //     let oldPrimTestPath = path.clone();

//     //     // TODO
//     //     // Find out if the path already has a dup suffix number
//     //     // static const std::regex kNodeNameEndsWithUnderscoreNumber(
//     //     // "(_)([0-9]+)$", std::regex_constants::icase | std::regex_constants::optimize);
//     //     // std::smatch m;
//     //     // if (std::regex_search(path, m, kNodeNameEndsWithUnderscoreNumber))
//     //     // {
//     //     // std::string dupSuffixStr = m[m.size() - 1];
//     //     // dupSuffix = std::strtoul(dupSuffixStr.c_str(), nullptr, 0);
//     //     // path = m.prefix();
//     //     // }

//     //     // for (;;)
//     //     // {
//     //     // // If the node already exists, append a "_n" to the end
//     //     // oldPrim = stage->GetPrimAtPath(pxr::SdfPath(oldPrimTestPath));
//     //     // if (oldPrim.IsValid())
//     //     // {
//     //     // oldPrimTestPath = std::string(path) + "_" + std::to_string(dupSuffix++);
//     //     // }
//     //     // else
//     //     // {
//     //     // newPrimPath = oldPrimTestPath;
//     //     // break;
//     //     // }
//     //     // }
//     //     // return newPrimPath;

//     //     // todo!()
//     //     path
//     // }

//     // // pub fn create_prim() -> Pin<Box<pxr::UsdPrim>> {
//     // //     let mut context = omni::usd::UsdContext::get_context("");
//     // //     let mut stage = context.getStage();
//     // //     // let mut stage: Pin<Box<pxr::UsdStage>> =
//     // //     //     unsafe { Box::into_pin(Box::from_raw(std::mem::transmute(stage.into_raw()))) };

//     // //     let mut stage = unsafe { Box::into_pin(Box::from_raw(stage.into_raw())) };

//     // //     // let prim_path = findNextNoneExisitingNodePath(&mut stage, "test", true);
//     // //     // let prim_path = pxr::SdfPath::try_from(prim_path.as_str()).unwrap();

//     // //     // let prim_path_string =
//     // //     //     findNextNoneExisitingNodePath(unsafe { std::mem::transmute(stage) }, "test", true);

//     // //     // let_cxx_string!(prim_path_str = prim_path_string);
//     // //     // let mut prim_path_str = ManuallyDrop::new(prim_path_str);
//     // //     // let prim_path = pxr::SdfPath::new1(&prim_path_str).within_box();

//     // //     // let_cxx_string!(prim_type_str = "Xform");
//     // //     // let mut prim_type_str = ManuallyDrop::new(prim_type_str);
//     // //     // let prim_type = pxr::TfToken::new3(&prim_type_str).within_box();

//     // //     // let prim = stage
//     // //     //     .as_mut()
//     // //     //     .unwrap()
//     // //     //     .as_mut()
//     // //     //     .DefinePrim(&prim_path, &prim_type);

//     // //     // unsafe { ManuallyDrop::drop(&mut prim_path_str) };
//     // //     // unsafe { ManuallyDrop::drop(&mut prim_type_str) };

//     // //     stage.prim.within_box()
//     // // }

//     #[test]
//     fn sim_app() {
//         let launch_config = omni::kit::AppDesc::builder()
//             .experience(std::path::Path::new(
//                 "apps/omni.simforge.kit",
//                 // &carb_app_path().join("apps").join("omni.app.full.kit"),
//             ))
//             .kit_args(
//                 omni::kit::AppDesc::kit_args_builder()
//                     .headless(false)
//                     .build()
//                     .unwrap(),
//             )
//             .build()
//             .unwrap();
//         let mut app = SimulationApp::new(&launch_config).unwrap();

//         // let string = String::from("usd/test.usda");
//         // let_cxx_string!(identifier = string);
//         // let mut stage =
//         //     pxr::UsdStage::CreateNew(&identifier, pxr::UsdStage_InitialLoadSet::LoadAll)
//         //         .within_box();

//         // let usd_path_str = "usd/test.usda";
//         // let mut stage = pxr::UsdStage::CreateNew(
//         //     &make_string(usd_path_str),
//         //     pxr::UsdStage_InitialLoadSet::LoadAll,
//         // )
//         // .within_box();
//         // let mut stage = pxr::UsdStage::Open(
//         //     &make_string("home/andrej/test.usdc"),
//         //     pxr::UsdStage_InitialLoadSet::LoadAll,
//         // )
//         // .within_box();

//         // let mut cache = pxr::UsdUtilsStageCache::get();
//         // let _usd_cache_context = ManuallyDrop::new(pxr::UsdStageCacheContext::new(&cache));
//         // let id = pxr::UsdStageCache::Insert(cache.as_mut(), &stage).within_box();
//         // stage.as_deref_mut().Save();

//         // {
//         //     let mut root_layer = stage.GetRootLayer().within_box();
//         //     let x = root_layer
//         //         .as_deref_mut()
//         //         .InsertSubLayerPath(&make_string("target/test.usdc"), autocxx::c_int(0));
//         // }

//         // let mut context = omni::usd::UsdManager::get_context_from_stage_id(&id);
//         let mut context = omni::usd::UsdManager::create_context_default();
//         // context.as_mut().attach_stage(&id);

//         // let usd_path = std::ffi::CString::new("usd/test.usda")
//         //     .unwrap()
//         //     .into_raw();
//         // unsafe {
//         //     omni::usd::UsdContext::openStage1(
//         //         context.as_mut(),
//         //         usd_path,
//         //         omni::usd::UsdContextInitialLoadSet::eLoadAll,
//         //     );
//         // }

//         // let is_stage_created = app.create_new_stage();
//         let is_stage_created = context.as_mut().newStage1();
//         assert!(is_stage_created);
//         let mut stage = context.getStage().within_box();
//         // let mut stage: Pin<Box<pxr::UsdStageRefPtr>> = stage.as_ref().deref().into();
//         // let id = pxr::UsdStageCache::Insert(cache.as_mut(), &stage).within_box();
//         // stage.save();

//         // drop(stage);

//         // let is_stage_created = app.create_new_stage();
//         // assert!(is_stage_created);
//         // let mut stage = app.get_stage();
//         // let mut stage: Pin<Box<pxr::UsdStageRefPtr>> = stage.as_ref().deref().into();

//         // // stage.save();

//         // let mut context = omni::usd::UsdContext::get_context("");
//         // let cache = pxr::UsdUtilsStageCache::get();
//         // let id = cache.GetId(&stage).within_box();
//         // context.as_mut().attach_stage(&id);

//         // {
//         // let mut context = omni::usd::UsdContext::get_context("");
//         // let stage = context.as_mut().get_stage();

//         //     let prim_path = pxr::SdfPath::try_from(format!("/World").as_str()).unwrap();
//         //     let prim_type = pxr::TfToken::try_from("Xform").unwrap();

//         //     let _prim = stage.define_prim(&prim_path, &prim_type).unwrap();
//         // }

//         {
//             // context.as_mut().enableUsdLocking();

//             // let mut stage = cache.Find(&id).within_box();
//             // let mut stage = app.get_stage();

//             // let context = omni::usd::UsdContext::get_context("");
//             // let mut stage = context.getStage();

//             let has_default_prim = stage.HasDefaultPrim();
//             println!("Has default prim: {}", has_default_prim);
//             // let mut root_layer = stage.GetRootLayer();
//             // let default_prim = root_layer.GetDefaultPrim().within_box();
//             // let is_empty = default_prim.IsEmpty();
//             // println!("Default prim is empty: {}", is_empty);

//             // // pxr::UsdStage::Define

//             // // let prim_path = findNextNoneExisitingNodePath(&mut stage, "test", true);
//             // // let prim_path = pxr::SdfPath::try_from(prim_path.as_str()).unwrap();

//             // // let prim_path_string =
//             // //     findNextNoneExisitingNodePath(unsafe { std::mem::transmute(&stage) }, "test", true);

//             // // let mut default_prim = stage.GetDefaultPrim().within_box();
//             // // assert!(default_prim.IsDefined());

//             // let prim_path_string = "/World\n";
//             // let_cxx_string!(prim_path_str = prim_path_string);
//             // let prim_path_str = ManuallyDrop::new(prim_path_str);
//             // let prim_path = pxr::SdfPath::new1(&prim_path_str).within_box();

//             // let_cxx_string!(prim_type_str = "Xform");
//             // // let prim_type_str = ManuallyDrop::new(prim_type_str);
//             // let prim_type = pxr::TfToken::new3(&prim_type_str).within_box();

//             // // let prim = stage.define_prim(&prim_path, &prim_type);

//             // let prim = unsafe {
//             //     pxr::UsdStage::DefinePrim(
//             //         std::mem::transmute_copy(&mut stage),
//             //         &prim_path,
//             //         &prim_type,
//             //     )
//             //     .within_box()
//             // };

//             let prim_path = std::mem::ManuallyDrop::new(pxr::SdfPath::try_from("/World").unwrap());
//             let type_name = std::mem::ManuallyDrop::new(pxr::TfToken::try_from("Xform").unwrap());
//             // let prim = pxr::UsdGeomXform::Define(&stage, &prim_path).within_box();
//             // let prim =
//             //     pxr::UsdGeomXform::Define(unsafe { std::mem::transmute(&stage) }, &prim_path)
//             //         .within_box();
//             // let prim = stage.define_prim(&prim_path, &type_name);

//             // stage.set_default_prim(&prim);
//             // let x = stage.as_mut().deref_mut();
//             // Box::into_pin(unsafe { Box::from_raw(stage.as_mut().deref_mut().deref_mut()) })
//             //     .as_mut()
//             //     .SetDefaultPrim(&prim);

//             // let x: Pin<&mut pxr::UsdStage> =
//             //     unsafe { stage.as_mut().map_unchecked_mut(|x| x.deref_mut()) };

//             // let prim = unsafe { stage.as_mut().map_unchecked_mut(|x| x.deref_mut()) }
//             //     .DefinePrim(&prim_path, &type_name)
//             //     .within_box();
//             // unsafe { stage.as_mut().map_unchecked_mut(|x| x.deref_mut()) }.SetDefaultPrim(&prim);

//             let prim = stage
//                 .as_deref_mut()
//                 .DefinePrim(&prim_path, &type_name)
//                 .within_box();
//             stage.as_deref_mut().SetDefaultPrim(&prim);

//             stage.as_deref_mut().Save();

//             // let s= stage.as_mut();

//             // pxr::UsdStage::SetDefaultPrim(self: ::core::pin::Pin<&mut root::pxrInternal_v0_22::UsdStage>, prim);
//             // pxr::UsdStage::HasDefaultPrim(self: &root::pxrInternal_v0_22::UsdStage)
//             // pxr::UsdStage::SetDefaultPrim(self: ::core::pin::Pin<&mut root::pxrInternal_v0_22__pxrReserved__::UsdStage>, prim);
//             // pxr::UsdStage::HasDefaultPrim(self: &root::pxrInternal_v0_22__pxrReserved__::UsdStage)

//             // stage.save();

//             // pxr::UsdStage::define_prim3(
//             //     unsafe { std::mem::transmute(&*stage) },
//             //     &prim_path,
//             //     &prim_type,
//             // );

//             // let stage: Pin<Box<pxr::UsdStageWeakPtr>> = stage.as_ref().deref().into();
//             // unsafe {
//             //     pxr::UsdStage::SetDefaultPrim(std::mem::transmute(&stage), &prim);
//             // }

//             // let root_layer = stage.GetRootLayer();
//             // let prim_path = std::mem::ManuallyDrop::new(pxr::TfToken::try_from("/World").unwrap());
//             // root_layer.set_default_prim(&prim_path);

//             let has_default_prim = stage.HasDefaultPrim();
//             println!("AFTER: Has default prim: {}", has_default_prim);
//             // let mut root_layer = stage.GetRootLayer();
//             // let default_prim = root_layer.GetDefaultPrim().within_box();
//             // let is_empty = default_prim.IsEmpty();
//             // println!("AFTER: Default prim is empty: {}", is_empty);

//             // context.as_mut().disableUsdLocking();

//             // // let context = omni::usd::UsdContext::get_context("");
//             // // let mut stage2 = context.getStage();
//             // // let mut stage: Pin<Box<pxr::UsdStage>> = stage.into();
//             // // let prim = pxr::UsdStage::DefinePrim(stage, &prim_path, &prim_type).within_box();
//         }

//         // let stage: Pin<Box<pxr::UsdStageWeakPtr>> = stage.as_ref().deref().into();

//         let mut counter: usize = 1;
//         while app.is_running() {
//             app.update();

//             // context.as_mut().saveStage1();

//             // context.as_mut().enableUsdLocking();

//             // let mut stage = cache.Find(&id).within_box();
//             // let mut stage = app.get_stage();

//             if counter % 20 == 0 {
//                 let prim_path = std::mem::ManuallyDrop::new(
//                     pxr::SdfPath::try_from(format!("/World/cube{counter}").as_str()).unwrap(),
//                 );
//                 let type_name =
//                     std::mem::ManuallyDrop::new(pxr::TfToken::try_from("Cube").unwrap());
//                 let _prim = stage
//                     .as_deref_mut()
//                     .DefinePrim(&prim_path, &type_name)
//                     .within_box();

//                 stage.as_deref_mut().Save();
//             }

//             // let mut layer = stage.GetRootLayer();

//             // Print all prims in the stage
//             {
//                 // let stage = app.get_stage();
//                 // let stage: Pin<Box<pxr::UsdStageWeakPtr>> = stage.as_ref().deref().into();

//                 // let mut primrange = pxr::UsdPrimRange::Stage(
//                 //     unsafe { std::mem::transmute(&*stage) },
//                 //     &pxr::Usd_PrimFlagsPredicate::new().within_box(),
//                 // )
//                 // .within_box();

//                 let mut primrange = pxr::UsdPrimRange::AllPrims(
//                     &stage
//                         .as_deref_mut()
//                         .GetPrimAtPath(&std::mem::ManuallyDrop::new(
//                             pxr::SdfPath::try_from("/World").unwrap(),
//                         ))
//                         .within_box(),
//                 )
//                 .within_box();

//                 println!("\n");
//                 for prim in primrange.as_mut().iter() {
//                     println!(
//                         "Prim: {:?} ({:?})",
//                         // unsafe {
//                         //     std::ffi::CStr::from_ptr(prim.`)
//                         //         .to_str()
//                         //         .unwrap()
//                         // },
//                         (),
//                         unsafe {
//                             std::ffi::CStr::from_ptr(prim.GetTypeName().GetText())
//                                 .to_str()
//                                 .unwrap()
//                         }
//                     );
//                 }
//             }

//             // context.as_mut().disableUsdLocking();

//             counter += 1;
//         }
//     }
// }
