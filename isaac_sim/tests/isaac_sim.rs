//! Run isaac_sim tests.

#[cfg(test)]
mod tests {
    use autocxx::*;
    use isaac_sim::prelude::*;
    use omni_sys::structs::framework;
    use openusd::{
        pxr::{sdf::Path, tf::Token, usd::references_desc::AddReference, usd_geom::Mesh},
        *,
    };

    #[test]
    fn sim_app() {
        let launch_config = omni::kit::AppDesc::builder()
            .experience(std::path::Path::new(
                "apps/omni.simforge.kit",
            ))
            .kit_args(
                omni::kit::AppDesc::kit_args_builder()
                    .headless(true)
                    .build()
                    .unwrap(),
            )
            .build()
            .unwrap();
        let mut app = SimulationApp::new(&launch_config).unwrap();

        // let x = pxr::usd::StageCache::utils_get()
        //     .unwrap()
        //     .get_all_stages()
        //     .unwrap();

        // println!("n stages: {:?}", x.len());

        // app.run();

        // let val = autocxx::c_long(5);
        // let context_ptr = omni::usd::UsdManager::getContextFromStageId(val);
        // let val = autocxx::c_long(5);
        // autocxx::cxx::let_cxx_string!(val = "");
        // let context_ptr = omni::usd::UsdManager::getContext(&val);
        // let mut context = Box::into_pin(unsafe { Box::from_raw(context_ptr) });

        // let mut context = omni::usd::UsdManager::get_context_named("");

        // // let name = std::ffi::CString::new("").unwrap();
        // // let name_ptr = name.as_ptr() as *const std::os::raw::c_char;
        // // let context_ptr = unsafe {
        // //     cpp!([name_ptr as "const char *"] -> *mut omni::usd::UsdContext as "omni::usd::UsdContext *" {
        // //         return omni::usd::UsdManager::getContext(std::string(name_ptr));
        // //     })
        // // };
        // // let mut context = Box::into_pin(unsafe { Box::from_raw(context_ptr) });

        // // let mut is_stage_created = context.as_mut().getStageId();

        // // println!("is_stage_created: {:?}", is_stage_created);

        // let mut stage = context.as_mut().get_stage();

        // // let mut layer = stage.get_session_layer();

        // // layer.

        // for prim in stage.traverse().unwrap().iter() {
        //     // println!("Prim path: {:?}", prim.get_path().get_text());
        //     // println!("     type: {:?}", prim.get_type_name().get_text());
        // }

        // let mut prim = stage
        //     .get_prim_at_path(&Path::try_from("Environment").unwrap())
        //     .unwrap();

        // let mut prim = stage
        //     .define_prim(
        //         &Path::try_from("/custom_prim").unwrap(),
        //         &Token::try_from("Xform").unwrap(),
        //     )
        //     .unwrap();

        // stage.save().unwrap();

        // let mut mesh = Mesh::new(&prim);

        // stage
        //     .get_root_layer()
        //     .insert_sub_layer_path("target/test.usdc", None);

        // stage.save().unwrap();

        let mut x = 0;
        while app.is_running() {
            app.update();
            // x += 1;

            // {
            //     let mut context =
            //         std::mem::ManuallyDrop::new(omni::usd::UsdManager::get_context_named(""));
            //     let mut stage = context.as_mut().get_stage();

            //     let prim_path = pxr::sdf::Path::try_from(format!("/World_{}", x).as_str()).unwrap();
            //     let prim_type = pxr::tf::Token::try_from("Xform").unwrap();

            //     let mut prim = stage.define_prim(&prim_path, &prim_type).unwrap();

            //     // prim.get_references()
            //     //     .add_reference(AddReference {
            //     //         identifier: "target/test.usdc".into(),
            //     //         prim_path: Some(
            //     //             &pxr::sdf::Path::try_from(format!("/World_{}", x).as_str()).unwrap(),
            //     //         ),
            //     //     })
            //     //     .unwrap();

            //     // stage.save().unwrap();
            // }

            // {
            //     let mut context =
            //         std::mem::ManuallyDrop::new(omni::usd::UsdManager::get_context_named(""));
            //     let mut stage = context.as_mut().get_stage();

            //     println!("\n\n");
            //     for prim in stage.traverse().unwrap().iter() {
            //         // let prim_path = prim.get_path();
            //         let prim_type = prim.get_type_name();
            //         println!("Prim type: {:?}", prim_type.get_text());
            //     }
            // }

            // let x = pxr::usd::StageCache::utils_get()
            //     .unwrap()
            //     .get_all_stages()
            //     .unwrap();

            // println!("n stages: {:?}", x.len());
        }
    }
}
