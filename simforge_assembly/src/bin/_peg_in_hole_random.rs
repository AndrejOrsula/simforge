// use simforge_assembly::env::PegInHoleEnv;

fn main() {
    //     let mut env = PegInHoleEnv::new(
    //         std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    //             .parent()
    //             .unwrap()
    //             .join("assets")
    //             .join("meshes"),
    //         1,
    //         true,
    //     );

    //     // Start the timeline
    //     env.start_timeline();

    //     let (_observation, _info) = env.reset();
    //     while env.is_running() {
    //         if !env.is_playing() {
    //             continue;
    //         }
    //         let action: [f32; 6] = std::iter::repeat_with(|| 2.0 * (rand::random::<f32>() - 0.5))
    //             .take(6)
    //             .collect::<Vec<_>>()
    //             .try_into()
    //             .unwrap();

    //         let (observation, reward, terminated, truncated, _info) = env.step(action);

    //         println!();
    //         dbg!(action, observation, reward, terminated);

    //         if terminated || truncated {
    //             let (_observation, _info) = env.reset();
    //         }
    //     }
}
