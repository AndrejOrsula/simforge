use gymnasium::sys as gymnasium;
use pyo3::prelude::*;
use pyo3::{types::PyList, PyAny, ToPyObject};
use simforge_assembly::env::simforge;
use stable_baselines3_sys as sb3;
use std::path::PathBuf;

const MODE: Mode = Mode::Train;
const RENDER: bool = false;
const N_ENVS: usize = 32_usize.pow(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Train,
    Eval,
    Enjoy,
}

fn main() -> pyo3::PyResult<()> {
    pyo3::append_to_inittab!(simforge);

    pyo3::Python::with_gil(|py| {
        match MODE {
            Mode::Train => {
                let env = wrap_env(py, make_env(py)?)?;

                let policy = "MlpPolicy".to_object(py);
                let learning_rate = 0.0003_f64.into_py(py);
                let clip_range = 0.2_f64.into_py(py);
                let device = "auto".to_object(py);
                let none = py.None();

                let agent = sb3::ppo::PPO::new(
                    py,
                    policy.as_ref(py),
                    env,
                    learning_rate.as_ref(py),
                    2048,
                    256,
                    10,
                    0.99,
                    0.95,
                    clip_range.as_ref(py),
                    none.as_ref(py),
                    true,
                    0.0,
                    0.5,
                    0.5,
                    false,
                    -1,
                    None,
                    None,
                    None,
                    100,
                    None,
                    None,
                    1,
                    None,
                    device.as_ref(py),
                    true,
                )?;

                let logdir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .parent()
                    .unwrap()
                    .join("logdir")
                    .join("ppo")
                    .join("peg_in_hole");

                let new_logger = sb3::common::logger::configure(
                    py,
                    Some(logdir.to_str().unwrap().to_owned()),
                    Some(vec![
                        "stdout".to_owned(),
                        "csv".to_owned(),
                        "tensorboard".to_owned(),
                    ]),
                )?;
                agent.call_method1("set_logger", (new_logger,))?;

                let checkpoint_callback = sb3::common::callbacks::CheckpointCallback::new(
                    py,
                    1000,
                    logdir.to_str().unwrap(),
                    "rl_model",
                    false,
                    false,
                    1,
                )?;

                agent
                    .learn(py, 200_000_000, checkpoint_callback, 2, "PPO", true, false)
                    .map_err(|e| {
                        e.print_and_set_sys_last_vars(py);
                        e
                    })?;

                agent.call_method1("save", (logdir.join("model"),))?;

                env.call_method0("close")?;
            }

            Mode::Eval => {
                let _env = wrap_env(py, make_env(py)?)?;
            }

            Mode::Enjoy => {
                let _env = wrap_env(py, make_env(py)?)?;
            }
        }

        Ok(())
    })
}

fn make_env(py: pyo3::prelude::Python<'_>) -> pyo3::PyResult<&pyo3::types::PyAny> {
    let simforge = PyModule::import(py, "simforge")?;

    let env = simforge.getattr("PyPegInHoleEnvParallel")?.call1((
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("assets")
            .join("meshes"),
        N_ENVS,
        RENDER,
    ))?;

    // Start the timeline
    env.call_method0("start_timeline")?;

    Ok(env)
}

fn wrap_env<'py>(
    py: pyo3::prelude::Python<'py>,
    env: &'py pyo3::types::PyAny,
) -> pyo3::PyResult<&'py pyo3::types::PyAny> {
    const SB3_WRAPPER_CODE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/python/sb3_wrapper.py"
    ));

    PyModule::from_code(
        py,
        SB3_WRAPPER_CODE,
        concat!(env!("CARGO_MANIFEST_DIR"), "/src/python/sb3_wrapper.py"),
        "sb3_wrapper",
    )?
    .getattr("SingleProcessVecEnv")?
    .call1((env,))
}
