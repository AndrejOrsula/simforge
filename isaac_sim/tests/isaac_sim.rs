//! Run isaac_sim tests.

#[cfg(test)]
mod tests {
    use isaac_sim::prelude::*;

    #[test]
    fn sim_app() {
        let carb_app_path = carb_app_path();
        let launch_config = omni::kit::AppDesc::builder()
            .experience(carb_app_path.join("apps").join("omni.app.full.kit"))
            .kit_args(omni::kit::AppDesc::kit_args_builder().build().unwrap())
            .build()
            .unwrap();

        let mut app = SimulationApp::new(&launch_config).unwrap();

        std::thread::sleep(std::time::Duration::from_secs(30));

        drop(app);
    }
}
