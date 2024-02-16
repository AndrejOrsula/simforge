use itertools::Itertools;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3::{PyAny, ToPyObject};
use simforge_assembly::env::simforge;
use stable_baselines3_sys as sb3;
use std::path::PathBuf;

const MODE: Mode = Mode::Train;
const RENDER: bool = false;
const N_ENVS: usize = 32_usize.pow(2);
const CONTINUE_TRAINING: bool = true;
const DETERMINISTIC_EVAL: bool = false;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Train,
    Eval,
    Enjoy,
}

fn main() -> pyo3::PyResult<()> {
    pyo3::append_to_inittab!(simforge);

    let logdir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("logdir")
        .join("sac_final")
        .join("peg_in_hole");

    pyo3::Python::with_gil(|py| {
        let device = "auto".to_object(py);

        match MODE {
            Mode::Train => {
                let env = wrap_env(py, make_env(py, true)?, &logdir)?;

                let policy = "MlpPolicy".to_object(py);
                let learning_rate = 0.00008_f64.into_py(py);
                let train_freq =
                    pyo3::types::PyTuple::new(py, [1_i64.into_py(py), "step".into_py(py)]);
                // let ent_coef = "auto".to_object(py);
                let ent_coef = 0.0003_f64.into_py(py);
                let target_entropy = "auto".to_object(py);
                let device = "auto".to_object(py);

                let policy_kwargs = PyDict::new(py);
                policy_kwargs.set_item("share_features_extractor", false)?;
                let net_arch = PyDict::new(py);
                net_arch.set_item("pi", vec![512, 512])?;
                net_arch.set_item("qf", vec![512, 512])?;
                policy_kwargs.set_item("net_arch", net_arch)?;
                // policy_kwargs.set_item("activation_fn", py.import("torch.nn")?.getattr("ReLU")?)?;

                let model_checkpoint = find_last_checkpoint(&logdir);
                // TODO: Fix reset_num_timesteps everywhere like here
                let reset_num_timesteps = model_checkpoint.is_none();
                let agent = if let Some(load_model_path) = find_last_checkpoint(&logdir) {
                    println!("Loading model from {}", load_model_path.display());
                    sb3::sac::SAC::load(
                        py,
                        &load_model_path,
                        env,
                        device.as_ref(py),
                        None,
                        false,
                        true,
                        PyDict::new(py),
                    )?
                    .extract()?
                } else {
                    sb3::sac::SAC::new(
                        py,
                        policy.as_ref(py),
                        env,
                        learning_rate.as_ref(py),
                        20_000_000,
                        (N_ENVS * 500) as i64,
                        (N_ENVS * 4) as i64,
                        0.005,
                        0.997,
                        train_freq.as_ref(),
                        8,
                        None,
                        None,
                        None,
                        false,
                        ent_coef.as_ref(py),
                        1,
                        target_entropy.as_ref(py),
                        false,
                        -1,
                        false,
                        100,
                        None,
                        Some(policy_kwargs),
                        1,
                        None,
                        device.as_ref(py),
                        true,
                    )?
                };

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
                    5_000,
                    logdir.to_str().unwrap(),
                    "rl_model",
                    false,
                    false,
                    1,
                )?;
                agent
                    .learn(
                        py,
                        100_000_000,
                        checkpoint_callback,
                        128,
                        "SAC",
                        reset_num_timesteps,
                        false,
                    )
                    .map_err(|e| {
                        e.print_and_set_sys_last_vars(py);
                    })
                    .unwrap();
                agent.call_method1("save", (logdir.join("model"),))?;
                env.call_method0("close")?;
            }

            Mode::Eval => {
                let env = wrap_env(py, make_env(py, false)?, &logdir)?;
                let load_model_path = find_last_checkpoint(&logdir).expect("No model to evaluate");
                let model = sb3::sac::SAC::load(
                    py,
                    &load_model_path,
                    env,
                    device.as_ref(py),
                    None,
                    false,
                    true,
                    PyDict::new(py),
                )?;
                let (mean_reward, std_reward): (f64, f64) =
                    sb3::common::evaluation::evaluate_policy(
                        py,
                        model,
                        env,
                        1_000_000,
                        DETERMINISTIC_EVAL,
                        false,
                        None,
                        None,
                        false,
                        true,
                    )?
                    .extract()?;
                println!("Mean reward: {mean_reward}, Std reward: {std_reward}");
            }

            Mode::Enjoy => {
                let env = wrap_env(py, make_env(py, false)?, &logdir)?;
                let load_model_path = find_last_checkpoint(&logdir).expect("No model to evaluate");
                let model = sb3::sac::SAC::load(
                    py,
                    &load_model_path,
                    env,
                    device.as_ref(py),
                    None,
                    false,
                    true,
                    PyDict::new(py),
                )?;

                let predict_kwargs = PyDict::new(py);
                predict_kwargs.set_item("deterministic", DETERMINISTIC_EVAL)?;

                let mut observation = env.call_method0("reset")?;
                loop {
                    let (action, _states) = model
                        .call_method("predict", (observation,), Some(predict_kwargs))?
                        .extract::<(&PyAny, &PyAny)>()?;

                    let (obs, _rew, _done, _info) = env
                        .call_method1("step", (action,))?
                        .extract::<(&PyAny, &PyAny, &PyAny, &PyAny)>()?;
                    observation = obs;
                }
            }
        }

        Ok(())
    })
}

fn find_last_checkpoint(logdir: &std::path::Path) -> Option<std::path::PathBuf> {
    if !CONTINUE_TRAINING || !logdir.is_dir() {
        return None;
    }

    // Load logdir/model.zip if exists
    if logdir.join("model.zip").exists() {
        return Some(logdir.join("model.zip"));
    }

    let checkpoints = logdir
        .read_dir()
        .unwrap()
        .filter_map(|entry| {
            entry.ok().and_then(|entry| {
                entry.file_name().into_string().ok().and_then(|file_name| {
                    file_name
                        .strip_prefix("rl_model_")
                        .and_then(|file_name| file_name.strip_suffix("_steps.zip"))
                        .and_then(|file_name| file_name.parse::<usize>().ok())
                })
            })
        })
        .collect_vec();

    if checkpoints.is_empty() {
        return None;
    }

    let last_checkpoint = checkpoints.iter().max().unwrap();
    Some(logdir.join(format!("rl_model_{last_checkpoint}_steps.zip")))
}

fn make_env(
    py: pyo3::prelude::Python<'_>,
    curriculum_active: bool,
) -> pyo3::PyResult<&pyo3::types::PyAny> {
    let simforge = PyModule::import(py, "simforge")?;

    let env = simforge.getattr("PyPegInHoleEnvParallel")?.call1((
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join("assets")
            .join("meshes"),
        N_ENVS,
        RENDER,
        curriculum_active,
    ))?;

    // Start the timeline
    env.call_method0("start_timeline")?;

    Ok(env)
}

fn wrap_env<'py>(
    py: pyo3::prelude::Python<'py>,
    env: &'py pyo3::types::PyAny,
    logdir: &std::path::Path,
) -> pyo3::PyResult<&'py pyo3::types::PyAny> {
    const SB3_WRAPPER_CODE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/python/sb3_wrapper.py"
    ));

    let env = PyModule::from_code(
        py,
        SB3_WRAPPER_CODE,
        concat!(env!("CARGO_MANIFEST_DIR"), "/src/python/sb3_wrapper.py"),
        "sb3_wrapper",
    )?
    .getattr("SingleProcessVecEnv")?
    .call1((env,))?;
    let env = sb3::common::vec_env::VecMonitor::new(
        py,
        env.extract()?,
        Some(logdir.join("monitor").to_str().unwrap().to_owned()),
        &["is_success".to_owned()],
    )?;

    env.extract()
}
