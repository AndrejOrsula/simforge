use itertools::Itertools;
use simforge_assembly::env::PegInHoleEnv;

fn main() {
    const N_ENVS: usize = 4_usize.pow(2);
    let mut env = PegInHoleEnv::new(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("assets")
            .join("meshes"),
        N_ENVS,
    );

    // Start the timeline
    env.start_timeline();

    env.reset();

    // Run the simulation while setting random target velocities for the pegs
    while env.is_running() {
        if !env.is_playing() {
            continue;
        }

        let target_vel = (0..N_ENVS)
            .map(|_| {
                let target_vel_linear = std::iter::repeat_with(|| rand::random::<f32>() - 0.5);
                let target_vel_angular =
                    std::iter::repeat_with(|| 360.0 * (rand::random::<f32>() - 0.5));
                let target_vel: [f32; 6] = target_vel_linear
                    .take(3)
                    .chain(target_vel_angular.take(3))
                    .collect_vec()
                    .try_into()
                    .unwrap();
                target_vel
            })
            .collect_vec();

        env.step(&target_vel);
    }
}
