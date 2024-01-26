use std::path::PathBuf;

use dreamerv3::behaviors::Random;
use dreamerv3_sys as dreamerv3;
use gymnasium::sys as gymnasium;
use itertools::Itertools;
use pyo3::{
    types::{PyBool, PyDict, PyList},
    IntoPy, PyAny, ToPyObject,
};

const ENV_ID: &str = "MountainCarContinuous-v0";
const MODE: Mode = Mode::Random;
const RENDER: bool = true;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Train,
    Eval,
    Random,
}

pub fn main() -> pyo3::PyResult<()> {
    pyo3::Python::with_gil(|py| {
        let config = config_dreamerv3(py, MODE == Mode::Train)?;

        // Create logdir directory
        let logdir: PathBuf = config.get_item("logdir")?.extract()?;
        std::fs::create_dir_all(&logdir)?;

        // // Save config
        // config.save(py, logdir.join("config.yaml").to_object(py).as_ref(py))?;

        // Extract args passed for train/eval
        let args: &PyDict = config.get_item("run")?.extract()?;
        args.set_item("logdir", &logdir)?;
        args.set_item(
            "batch_steps",
            config.get_item("batch_size")?.extract::<u64>()?
                * config
                    .get_item("batch_length")?
                    .extract::<u64>()
                    .map_err(|e| {
                        e.print_and_set_sys_last_vars(py);
                        e
                    })?,
        )?;
        let args =
            dreamerv3::embodied::config::Config::new(py, (args,), pyo3::types::PyDict::new(py))?;

        let step = dreamerv3::embodied::Counter::new(py, 0)?;
        let outputs = PyList::new(
            py,
            [dreamerv3::embodied::TensorBoardOutput::new(
                py,
                logdir.to_object(py).as_ref(py),
                20,
                1_000_000_000,
                true,
            )?],
        );
        let logger = dreamerv3::embodied::Logger::new(py, step, outputs, 1)?;

        match MODE {
            Mode::Train => {
                let samples_per_insert = py.None();
                let replay = dreamerv3::embodied::replay::Uniform::new(
                    py,
                    config
                        .get_item("batch_length")?
                        .extract::<u64>()
                        .map_err(|e| {
                            e.print_and_set_sys_last_vars(py);
                            e
                        })?,
                    config
                        .get_item("replay_size")?
                        .extract::<u64>()
                        .map_err(|e| {
                            e.print_and_set_sys_last_vars(py);
                            e
                        })?,
                    &logdir.join("replay"),
                    config.get_item("replay_online")?.extract().map_err(|e| {
                        e.print_and_set_sys_last_vars(py);
                        e
                    })?,
                    1024,
                    1,
                    samples_per_insert.as_ref(py),
                    10000,
                    0,
                )
                .map_err(|e| {
                    e.print_and_set_sys_last_vars(py);
                    e
                })?;

                let env = wrap_env(
                    py,
                    make_env(py).map_err(|e| {
                        e.print_and_set_sys_last_vars(py);
                        e
                    })?,
                )
                .map_err(|e| {
                    e.print_and_set_sys_last_vars(py);
                    e
                })?;

                let agent = dreamerv3::Agent::new(
                    py,
                    (
                        env.obs_space(py).map_err(|e| {
                            e.print_and_set_sys_last_vars(py);
                            e
                        })?,
                        env.act_space(py).map_err(|e| {
                            e.print_and_set_sys_last_vars(py);
                            e
                        })?,
                        step,
                        config,
                    ),
                    pyo3::types::PyDict::new(py),
                )
                .map_err(|e| {
                    e.print_and_set_sys_last_vars(py);
                    e
                })?;

                dreamerv3::embodied::run::train(py, agent, env, replay, logger, args).map_err(
                    |e| {
                        e.print_and_set_sys_last_vars(py);
                        e
                    },
                )?;

                env.close(py).map_err(|e| {
                    e.print_and_set_sys_last_vars(py);
                    e
                })?;
            }

            Mode::Eval => {
                todo!()
            }

            Mode::Random => {
                let env = make_env(py).map_err(|e| {
                    e.print_and_set_sys_last_vars(py);
                    e
                })?;
                let reset_ret = env.reset(py, None, None)?;
                let (_observation, _info) = reset_ret;
                loop {
                    let action_space = env.action_space(py)?;
                    let action = action_space.sample(py, None)?;
                    let step_ret = env.step(py, action)?;
                    let (_observation, _reward, terminated, truncated, _info) = step_ret;
                    if terminated || truncated {
                        let reset_ret = env.reset(py, None, None)?;
                        let (_observation, _info) = reset_ret;
                    }
                }
            }
        }

        Ok(())
    })
}

fn make_env<'py>(py: pyo3::prelude::Python<'py>) -> pyo3::PyResult<&'py gymnasium::Env> {
    let kwargs = pyo3::types::PyDict::new(py);
    if RENDER {
        kwargs.set_item("render_mode", "human").unwrap();
    } else {
        kwargs.set_item("render_mode", "rgb_array").unwrap();
    }
    let env_id = pyo3::types::PyString::new(py, ENV_ID);
    gymnasium::make(py, env_id, None, None, None, None, kwargs)
}

fn wrap_env<'py>(
    py: pyo3::prelude::Python<'py>,
    env: &'py gymnasium::Env,
) -> pyo3::PyResult<&'py dreamerv3::embodied::batch::BatchEnv> {
    let env = dreamerv3::embodied::envs::FromGymnasium::new(
        py,
        env,
        "vector",
        "action",
        pyo3::types::PyDict::new(py),
    )?;
    let envs = pyo3::types::PyList::new(py, [env]);
    dreamerv3::embodied::batch::BatchEnv::new(py, envs, false)
}

fn config_dreamerv3(
    py: pyo3::prelude::Python<'_>,
    train: bool,
) -> Result<&dreamerv3::embodied::config::Config, pyo3::prelude::PyErr> {
    let config: &PyDict = dreamerv3::embodied::config::Config::new(
        py,
        (dreamerv3::configs(py)?.get_item("defaults")?.unwrap(),),
        pyo3::types::PyDict::new(py),
    )?
    .extract()?;

    config.set_item(
        "logdir",
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("logdir")
            .join(ENV_ID),
    )?;
    config.set_item("jax.platform", "cpu")?;
    config.set_item("jax.precision", "float32")?;
    config.set_item("jax.prealloc", true)?;
    config.set_item("imag_horizon", 15)?;
    // encoder/decoder obs keys
    config.set_item("encoder.mlp_keys", "vector")?;
    config.set_item("decoder.mlp_keys", "vector")?;
    // encoder
    config.set_item("encoder.mlp_layers", 2)?;
    config.set_item("encoder.mlp_units", 128)?;
    // decoder
    config.set_item("decoder.mlp_layers", 2)?;
    config.set_item("decoder.mlp_units", 128)?;
    // rssm
    config.set_item("rssm.deter", 128)?;
    config.set_item("rssm.units", 128)?;
    config.set_item("rssm.stoch", 32)?;
    config.set_item("rssm.classes", 32)?;
    // actor
    config.set_item("actor.layers", 2)?;
    config.set_item("actor.units", 128)?;
    // critic
    config.set_item("critic.layers", 2)?;
    config.set_item("critic.units", 128)?;
    // reward
    config.set_item("reward_head.layers", 2)?;
    config.set_item("reward_head.units", 128)?;
    // cont
    config.set_item("cont_head.layers", 2)?;
    config.set_item("cont_head.units", 128)?;
    // disag
    config.set_item("disag_head.layers", 2)?;
    config.set_item("disag_head.units", 128)?;

    if train {
        let num_envs = 1;
        config.set_item("jax.platform", "gpu")?;
        config.set_item("envs.amount", num_envs)?;
        config.set_item("run.actor_batch", num_envs)?;
        config.set_item("replay_size", 1_000_000)?;
        config.set_item("run.steps", 5_000_000)?;
        config.set_item("run.log_every", 1024)?;
        config.set_item("run.train_ratio", 512)?;
        config.set_item("batch_size", 32)?;
        config.set_item("batch_length", 64)?;
        // config.set_item("batch_size", 32)?;
        // config.set_item("batch_length", 64)?;
    }

    let config = dreamerv3::embodied::Flags::new(py, (config,), pyo3::types::PyDict::new(py))?;
    let config = config.parse(py, PyList::empty(py), PyBool::new(py, true))?;
    config.extract()
}
