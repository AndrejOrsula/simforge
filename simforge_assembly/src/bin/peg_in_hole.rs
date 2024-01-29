use itertools::Itertools;
use simforge_assembly::env::PegInHoleEnv;

fn main() {
    const N_ENVS: usize = 1_usize.pow(2);
    let mut env = PegInHoleEnv::new(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("assets")
            .join("meshes"),
        N_ENVS,
        true,
    );

    // Start the timeline
    env.start_timeline();

    env.reset();

    let (_observation, _info) = env.reset();
    while env.is_running() {
        if !env.is_playing() {
            continue;
        }
        let action: [f32; 6] = std::iter::repeat_with(|| 2.0 * (rand::random::<f32>() - 0.5))
            .take(6)
            .collect_vec()
            .try_into()
            .unwrap();

        let (observation, reward, terminated, truncated, _info) = env.step(action);

        println!();
        dbg!(action, observation, reward, terminated);

        if terminated || truncated {
            let (_observation, _info) = env.reset();
        }
    }
}
