# Copyright (c) 2022-2024, The ORBIT Project Developers.
# All rights reserved.
#
# SPDX-License-Identifier: BSD-3-Clause

"""Script to train RL agent with dreamerv3.

Since DreamerV3 does not support buffers living on GPU directly,
we recommend using smaller number of environments. Otherwise,
there will be significant overhead in GPU->CPU transfer.
"""

from __future__ import annotations

"""Launch Isaac Sim Simulator first."""


import argparse
import os

from omni.isaac.orbit.app import AppLauncher

# add argparse arguments
parser = argparse.ArgumentParser(description="Train an RL agent with dreamerv3.")
parser.add_argument(
    "--video", action="store_true", default=False, help="Record videos during training."
)
parser.add_argument(
    "--video_length",
    type=int,
    default=200,
    help="Length of the recorded video (in steps).",
)
parser.add_argument(
    "--video_interval",
    type=int,
    default=2000,
    help="Interval between video recordings (in steps).",
)
parser.add_argument(
    "--cpu", action="store_true", default=False, help="Use CPU pipeline."
)
parser.add_argument(
    "--disable_fabric",
    action="store_true",
    default=False,
    help="Disable fabric and use USD I/O operations.",
)
parser.add_argument(
    "--num_envs", type=int, default=None, help="Number of environments to simulate."
)
parser.add_argument("--task", type=str, default=None, help="Name of the task.")
parser.add_argument(
    "--seed", type=int, default=None, help="Seed used for the environment"
)
# append AppLauncher cli args
AppLauncher.add_app_launcher_args(parser)
# parse the arguments
args_cli = parser.parse_args()

# # launch the simulator
# config = {"headless": args_cli.headless}
# # load cheaper kit config in headless
# if args_cli.headless:
#     app_experience = f"{os.environ['EXP_PATH']}/omni.isaac.sim.python.gym.headless.kit"
# else:
#     app_experience = f"{os.environ['EXP_PATH']}/omni.isaac.sim.python.kit"
# # launch omniverse app
# app_launcher = AppLauncher(args_cli, experience=app_experience)
# launch omniverse app
app_launcher = AppLauncher(args_cli)
simulation_app = app_launcher.app

"""Rest everything follows."""

import os
from datetime import datetime

import dreamerv3
import gymnasium as gym
import omni.isaac.assembly_tasks  # noqa: F401
import omni.isaac.contrib_tasks  # noqa: F401
import omni.isaac.orbit_tasks  # noqa: F401
from dreamerv3 import embodied
from omni.isaac.orbit.utils.dict import print_dict
from omni.isaac.orbit.utils.io import dump_pickle, dump_yaml
from omni.isaac.orbit_tasks.utils import load_cfg_from_registry, parse_env_cfg
from omni.isaac.orbit_tasks.utils.wrappers.dreamerv3 import (
    EmbodiedEnvWrapper,
    process_dreamerv3_cfg,
)


def main():
    """Train with DreamerV3 agent."""
    # parse configuration
    env_cfg = parse_env_cfg(
        args_cli.task,
        use_gpu=not args_cli.cpu,
        num_envs=args_cli.num_envs,
        use_fabric=not args_cli.disable_fabric,
    )
    agent_cfg = load_cfg_from_registry(args_cli.task, "dreamerv3_cfg_entry_point")

    # override configuration with command line arguments
    if args_cli.seed is not None:
        agent_cfg["seed"] = args_cli.seed

    # directory for logging into
    logdir = os.path.join(
        "logs", "dreamerv3", args_cli.task, datetime.now().strftime("%Y-%m-%d_%H-%M-%S")
    )
    # logdir = os.path.join("logs", "dreamerv3", args_cli.task, "2024-03-24_11-36-31")
    # dump the configuration into log-directory
    dump_yaml(os.path.join(logdir, "params", "env.yaml"), env_cfg)
    dump_yaml(os.path.join(logdir, "params", "agent.yaml"), agent_cfg)
    dump_pickle(os.path.join(logdir, "params", "env.pkl"), env_cfg)
    dump_pickle(os.path.join(logdir, "params", "agent.pkl"), agent_cfg)

    # post-process agent configuration
    agent_cfg = process_dreamerv3_cfg(agent_cfg, args_cli.num_envs)  # type: ignore
    run_args = embodied.Config(
        **agent_cfg.run,
        logdir=logdir,
        batch_steps=agent_cfg.batch_size * agent_cfg.batch_length,
    )

    # create isaac environment
    env = gym.make(
        args_cli.task, cfg=env_cfg, render_mode="rgb_array" if args_cli.video else None
    )

    from omni.isaac.orbit.sim import SimulationContext

    sim = SimulationContext.instance()
    for _ in range(256):
        sim.render()

    # wrap for video recording
    if args_cli.video:
        video_kwargs = {
            "video_folder": os.path.join(logdir, "videos"),
            "step_trigger": lambda step: step % args_cli.video_interval == 0,
            "video_length": args_cli.video_length,
            "disable_logger": True,
        }
        print("[INFO] Recording videos during training.")
        print_dict(video_kwargs, nesting=4)
        env = gym.wrappers.RecordVideo(env, **video_kwargs)

    # wrap around environment for DreamerV3
    env = EmbodiedEnvWrapper(
        env,
    )

    # set the seed
    env.seed(seed=agent_cfg.seed)

    # configure the logger
    step = embodied.Counter()
    logger = embodied.Logger(
        step,
        [
            embodied.logger.TerminalOutput(agent_cfg.filter),
            # embodied.logger.JSONLOutput(logdir, 'metrics.jsonl'),
            # embodied.logger.JSONLOutput(logdir, 'scores.jsonl', 'episode/score'),
            embodied.logger.TensorBoardOutput(logdir),
        ],
        1,
    )

    # create replay buffer
    replay = dreamerv3.train.make_replay(agent_cfg, f"{logdir}/replay")

    try:
        # create agent from dreamerv3
        agent = dreamerv3.Agent(env.obs_space, env.act_space, step, agent_cfg)

        # train the agent
        embodied.run.train(agent, env, replay, logger, run_args)

    finally:
        # close the simulator
        env.close()


if __name__ == "__main__":
    # run the main function
    main()
    # close sim app
    simulation_app.close()
