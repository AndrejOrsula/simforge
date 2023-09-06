//! Run isaac_sim tests.

#[cfg(test)]
mod tests {
    use isaac_sim::prelude::*;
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

        let mut context = omni::usd::UsdContext::get_context("");
        let is_stage_created = context.as_mut().newStage1();
        assert!(is_stage_created);

        // {
        //     let mut context =
        //         std::mem::ManuallyDrop::new(omni::usd::UsdContext::get_context("");
        //     let stage = context.as_mut().get_stage();

        //     let prim_path = pxr::sdf::Path::try_from(format!("/World").as_str()).unwrap();
        //     let prim_type = pxr::tf::Token::try_from("Xform").unwrap();

        //     let _prim = stage.define_prim(&prim_path, &prim_type).unwrap();
        // }

        while app.is_running() {
            app.update();

            // Print all prims in the stage
            {
                let mut context = omni::usd::UsdContext::get_context("");
                let stage = context.get_stage();

                println!("\n\n");
                for prim in stage.traverse().unwrap().iter() {
                    // let prim_path = prim.get_path();
                    let prim_type = prim.get_type_name();
                    println!("Prim type: {:?}", prim_type.get_text());
                }
            }
        }
    }
}
