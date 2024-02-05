// use dreamerv3_sys as dreamerv3;
// use gymnasium::sys as gymnasium;
// use itertools::Itertools;
// use pyo3::prelude::*;
// use pyo3::{
//     types::{PyBool, PyDict, PyList},
//     PyAny, ToPyObject,
// };
// use simforge_assembly::env::simforge;
// use std::path::PathBuf;

// const MODE: Mode = Mode::Train;
// const RENDER: bool = false;

// #[derive(Debug, Clone, Copy, PartialEq, Eq)]
// pub enum Mode {
//     Train,
//     Eval,
//     Random,
// }

// fn main() -> pyo3::PyResult<()> {
//     pyo3::append_to_inittab!(simforge);

//     pyo3::Python::with_gil(|py| {
//         let config = config_dreamerv3(py, MODE == Mode::Train)?;

//         // Create logdir directory
//         let logdir: PathBuf = config.get_item("logdir")?.extract()?;
//         std::fs::create_dir_all(&logdir)?;

//         // // Save config
//         // config.save(py, logdir.join("config.yaml").to_object(py).as_ref(py))?;

//         // Extract args passed for train/eval
//         let args: &PyDict = config.get_item("run")?.extract()?;
//         args.set_item("logdir", &logdir)?;
//         args.set_item(
//             "batch_steps",
//             config.get_item("batch_size")?.extract::<u64>()?
//                 * config
//                     .get_item("batch_length")?
//                     .extract::<u64>()
//                     .map_err(|e| {
//                         e.print_and_set_sys_last_vars(py);
//                         e
//                     })?,
//         )?;
//         let args =
//             dreamerv3::embodied::config::Config::new(py, (args,), pyo3::types::PyDict::new(py))?;

//         let step = dreamerv3::embodied::Counter::new(py, 0)?;
//         let outputs = PyList::new(
//             py,
//             [dreamerv3::embodied::TensorBoardOutput::new(
//                 py,
//                 logdir.to_object(py).as_ref(py),
//                 20,
//                 1_000_000_000,
//                 true,
//             )?],
//         );
//         let logger = dreamerv3::embodied::Logger::new(py, step, outputs, 1)?;

//         match MODE {
//             Mode::Train => {
//                 let env = wrap_env(
//                     py,
//                     make_env(py).map_err(|e| {
//                         e.print_and_set_sys_last_vars(py);
//                         e
//                     })?,
//                 )
//                 .map_err(|e| {
//                     e.print_and_set_sys_last_vars(py);
//                     e
//                 })?;

//                 let samples_per_insert = py.None();
//                 let replay = dreamerv3::embodied::replay::Uniform::new(
//                     py,
//                     config
//                         .get_item("batch_length")?
//                         .extract::<u64>()
//                         .map_err(|e| {
//                             e.print_and_set_sys_last_vars(py);
//                             e
//                         })?,
//                     config
//                         .get_item("replay_size")?
//                         .extract::<u64>()
//                         .map_err(|e| {
//                             e.print_and_set_sys_last_vars(py);
//                             e
//                         })?,
//                     &logdir.join("replay"),
//                     config.get_item("replay_online")?.extract().map_err(|e| {
//                         e.print_and_set_sys_last_vars(py);
//                         e
//                     })?,
//                     1024,
//                     1,
//                     samples_per_insert.as_ref(py),
//                     10000,
//                     0,
//                 )
//                 .map_err(|e| {
//                     e.print_and_set_sys_last_vars(py);
//                     e
//                 })?;

//                 let agent = dreamerv3::Agent::new(
//                     py,
//                     (
//                         env.obs_space(py).map_err(|e| {
//                             e.print_and_set_sys_last_vars(py);
//                             e
//                         })?,
//                         env.act_space(py).map_err(|e| {
//                             e.print_and_set_sys_last_vars(py);
//                             e
//                         })?,
//                         step,
//                         config,
//                     ),
//                     pyo3::types::PyDict::new(py),
//                 )
//                 .map_err(|e| {
//                     e.print_and_set_sys_last_vars(py);
//                     e
//                 })?;

//                 dreamerv3::embodied::run::train(py, agent, env, replay, logger, args).map_err(
//                     |e| {
//                         e.print_and_set_sys_last_vars(py);
//                         e
//                     },
//                 )?;
//             }

//             Mode::Eval => {
//                 let env = wrap_env(
//                     py,
//                     make_env(py).map_err(|e| {
//                         e.print_and_set_sys_last_vars(py);
//                         e
//                     })?,
//                 )
//                 .map_err(|e| {
//                     e.print_and_set_sys_last_vars(py);
//                     e
//                 })?;

//                 let agent = dreamerv3::Agent::new(
//                     py,
//                     (
//                         env.obs_space(py).map_err(|e| {
//                             e.print_and_set_sys_last_vars(py);
//                             e
//                         })?,
//                         env.act_space(py).map_err(|e| {
//                             e.print_and_set_sys_last_vars(py);
//                             e
//                         })?,
//                         step,
//                         config,
//                     ),
//                     pyo3::types::PyDict::new(py),
//                 )
//                 .map_err(|e| {
//                     e.print_and_set_sys_last_vars(py);
//                     e
//                 })?;

//                 let checkpoint = dreamerv3::embodied::checkpoint::Checkpoint::new(
//                     py,
//                     &logdir.join("checkpoint.ckpt"),
//                     true,
//                     true,
//                 )?;
//                 checkpoint.setattr("agent", agent)?;
//                 checkpoint.load(py, pyo3::types::PyList::new(py, ["agent"]))?;

//                 let driver = [dreamerv3::embodied::PolicyEvalDriver::new(py, agent)?; 1];

//                 let ret: &PyList = env
//                     .reset(py)
//                     .map_err(|e| {
//                         e.print_and_set_sys_last_vars(py);
//                         e
//                     })
//                     .map_err(|e| {
//                         e.print_and_set_sys_last_vars(py);
//                         e
//                     })?
//                     .extract()?;
//                 let mut observation = ret
//                     .iter()
//                     .map(|x| {
//                         let (obs, _) = x.extract::<(&PyAny, &PyAny)>().unwrap();
//                         obs
//                     })
//                     .collect_vec();
//                 let mut _reward;
//                 let mut _is_first;
//                 let mut is_last;
//                 loop {
//                     let action = driver[0].infer(py, observation[0]).map_err(|e| {
//                         e.print_and_set_sys_last_vars(py);
//                         e
//                     })?;
//                     let ret: &PyDict = env
//                         .step(py, action)
//                         .map_err(|e| {
//                             e.print_and_set_sys_last_vars(py);
//                             e
//                         })?
//                         .extract()?;
//                     (observation, _reward, _is_first, is_last) = (
//                         ret.get_item("vector")?.unwrap().extract::<Vec<&PyAny>>()?,
//                         ret.get_item("reward")?.unwrap().extract::<Vec<f64>>()?,
//                         ret.get_item("is_first")?
//                             .unwrap()
//                             .extract::<Vec<&PyAny>>()?,
//                         ret.get_item("is_last")?.unwrap().extract::<Vec<&PyAny>>()?,
//                     );
//                     if is_last[0].is_true()? {
//                         driver[0].reset(py)?;
//                         let ret: &PyList = env
//                             .reset(py)
//                             .map_err(|e| {
//                                 e.print_and_set_sys_last_vars(py);
//                                 e
//                             })
//                             .map_err(|e| {
//                                 e.print_and_set_sys_last_vars(py);
//                                 e
//                             })?
//                             .extract()?;
//                         observation = ret
//                             .iter()
//                             .map(|x| {
//                                 let (obs, _) = x.extract::<(&PyAny, &PyAny)>().unwrap();
//                                 obs
//                             })
//                             .collect_vec();
//                     }
//                 }
//             }

//             Mode::Random => {
//                 let env = make_env(py).map_err(|e| {
//                     e.print_and_set_sys_last_vars(py);
//                     e
//                 })?;
//                 let (_observation, _info) = env
//                     .call_method0("reset")?
//                     .extract::<(&pyo3::types::PyAny, &pyo3::types::PyAny)>()
//                     .unwrap();
//                 while env.call_method0("is_running")?.is_true()? {
//                     if !env.call_method0("is_playing")?.is_true()? {
//                         continue;
//                     }
//                     let action_space: &gymnasium::Space =
//                         env.getattr("action_space").unwrap().extract().unwrap();
//                     let action = action_space.sample(py, None).unwrap();
//                     let (_observation, _reward, terminated, truncated, _info) = env
//                         .call_method1("step", (action,))
//                         .unwrap()
//                         .extract::<(
//                             &pyo3::types::PyAny,
//                             &pyo3::types::PyAny,
//                             bool,
//                             bool,
//                             &pyo3::types::PyAny,
//                         )>()
//                         .unwrap();
//                     if terminated || truncated {
//                         let (_observation, _info) = env
//                             .call_method0("reset")
//                             .unwrap()
//                             .extract::<(&pyo3::types::PyAny, &pyo3::types::PyAny)>()
//                             .unwrap();
//                     }
//                 }
//             }
//         }

//         Ok(())
//     })
// }

// fn make_env(py: pyo3::prelude::Python<'_>) -> pyo3::PyResult<&pyo3::types::PyAny> {
//     let simforge = PyModule::import(py, "simforge")?;

//     const N_ENVS: usize = 1_usize.pow(2);
//     let env = simforge.getattr("PyPegInHoleEnv")?.call1((
//         std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
//             .parent()
//             .unwrap()
//             .join("assets")
//             .join("meshes"),
//         N_ENVS,
//         RENDER,
//     ))?;

//     // Start the timeline
//     env.call_method0("start_timeline")?;

//     env.call_method0("reset")?;

//     Ok(env)
// }

// fn wrap_env<'py>(
//     py: pyo3::prelude::Python<'py>,
//     env: &'py pyo3::types::PyAny,
// ) -> pyo3::PyResult<&'py dreamerv3::embodied::batch::BatchEnv> {
//     let env = dreamerv3::embodied::envs::FromGymnasium::new(
//         py,
//         env,
//         "vector",
//         "action",
//         pyo3::types::PyDict::new(py),
//     )?;
//     let envs = pyo3::types::PyList::new(py, [env]);
//     dreamerv3::embodied::batch::BatchEnv::new(py, envs, false)
// }

// fn config_dreamerv3(
//     py: pyo3::prelude::Python<'_>,
//     train: bool,
// ) -> Result<&dreamerv3::embodied::config::Config, pyo3::prelude::PyErr> {
//     let config: &PyDict = dreamerv3::embodied::config::Config::new(
//         py,
//         (dreamerv3::configs(py)?.get_item("defaults")?.unwrap(),),
//         pyo3::types::PyDict::new(py),
//     )?
//     .extract()?;

//     config.set_item(
//         "logdir",
//         PathBuf::from(env!("CARGO_MANIFEST_DIR"))
//             .join("logdir")
//             .join("peg_in_hole"),
//     )?;
//     config.set_item("jax.platform", "cpu")?;
//     config.set_item("jax.precision", "float32")?;
//     config.set_item("jax.prealloc", true)?;
//     config.set_item("imag_horizon", 20)?;
//     // encoder/decoder obs keys
//     config.set_item("encoder.mlp_keys", "vector")?;
//     config.set_item("decoder.mlp_keys", "vector")?;
//     // encoder
//     config.set_item("encoder.mlp_layers", 2)?;
//     config.set_item("encoder.mlp_units", 128)?;
//     // decoder
//     config.set_item("decoder.mlp_layers", 2)?;
//     config.set_item("decoder.mlp_units", 128)?;
//     // rssm
//     config.set_item("rssm.deter", 128)?;
//     config.set_item("rssm.units", 128)?;
//     config.set_item("rssm.stoch", 32)?;
//     config.set_item("rssm.classes", 32)?;
//     // actor
//     config.set_item("actor.layers", 2)?;
//     config.set_item("actor.units", 128)?;
//     // critic
//     config.set_item("critic.layers", 2)?;
//     config.set_item("critic.units", 128)?;
//     // reward
//     config.set_item("reward_head.layers", 2)?;
//     config.set_item("reward_head.units", 128)?;
//     // cont
//     config.set_item("cont_head.layers", 2)?;
//     config.set_item("cont_head.units", 128)?;
//     // disag
//     config.set_item("disag_head.layers", 2)?;
//     config.set_item("disag_head.units", 128)?;

//     if train {
//         let num_envs = 1;
//         config.set_item("jax.platform", "gpu")?;
//         config.set_item("envs.amount", num_envs)?;
//         config.set_item("run.actor_batch", num_envs)?;
//         config.set_item("replay_size", 1_000_000)?;
//         config.set_item("run.steps", 5_000_000)?;
//         config.set_item("run.log_every", 1024)?;
//         config.set_item("run.train_ratio", 256)?;
//         config.set_item("batch_size", 32)?;
//         config.set_item("batch_length", 64)?;
//     }

//     let config = dreamerv3::embodied::Flags::new(py, (config,), pyo3::types::PyDict::new(py))?;
//     let config = config.parse(py, PyList::empty(py), PyBool::new(py, true))?;
//     config.extract()
// }

fn main() {}
