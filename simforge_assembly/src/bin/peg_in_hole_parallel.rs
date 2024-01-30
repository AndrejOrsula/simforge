use simforge_assembly::env::PegInHoleEnvParallel;

fn main() {
    const N_ENVS: usize = 1_usize.pow(2);
    let mut env = PegInHoleEnvParallel::new(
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

    let _reset_ret = env.reset();
    while env.is_running() {
        if !env.is_playing() {
            continue;
        }
        let action: Vec<_> = (0..N_ENVS)
            .map(|_| {
                std::iter::repeat_with(|| 2.0 * (rand::random::<f32>() - 0.5))
                    .take(6)
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap()
            })
            .collect();

        let step_ret = env.step(&action);
        // dbg!(&step_ret);

        if step_ret
            .into_iter()
            .any(|(_obs, _reward, terminated, truncated, _info)| terminated || truncated)
        {
            let _reset_ret = env.reset();
        }
    }
}
