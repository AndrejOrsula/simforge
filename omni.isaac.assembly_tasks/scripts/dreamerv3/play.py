# Copyright (c) 2022-2024, The ORBIT Project Developers.
# All rights reserved.
#
# SPDX-License-Identifier: BSD-3-Clause

"""Script to play a checkpoint for a DreamerV3 agent."""

from __future__ import annotations

"""Launch Isaac Sim Simulator first."""

import argparse
import os

from omni.isaac.orbit.app import AppLauncher

# add argparse arguments
parser = argparse.ArgumentParser(
    description="Play a checkpoint of an RL agent from Stable-Baselines3."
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
    "--num_envs", type=int, default=1, help="Number of environments to simulate."
)
parser.add_argument("--task", type=str, default=None, help="Name of the task.")
parser.add_argument(
    "--checkpoint", type=str, default=None, help="Path to model checkpoint."
)
# append AppLauncher cli args
AppLauncher.add_app_launcher_args(parser)
# parse the arguments
args_cli = parser.parse_args()

# launch omniverse app
app_launcher = AppLauncher(args_cli)
simulation_app = app_launcher.app

"""Rest everything follows."""

import os

import dreamerv3
import gymnasium as gym
import omni.isaac.assembly_tasks  # noqa: F401
import omni.isaac.contrib_tasks  # noqa: F401
import omni.isaac.orbit_tasks  # noqa: F401
from dreamerv3 import embodied
from omni.isaac.orbit_tasks.utils.parse_cfg import (
    get_checkpoint_path,
    load_cfg_from_registry,
    parse_env_cfg,
)
from omni.isaac.orbit_tasks.utils.wrappers.dreamerv3 import (
    EmbodiedEnvWrapper,
    process_dreamerv3_cfg,
)


def main():
    """Play with DreamerV3 agent."""
    # parse configuration
    env_cfg = parse_env_cfg(
        args_cli.task,
        use_gpu=not args_cli.cpu,
        num_envs=args_cli.num_envs,
        use_fabric=not args_cli.disable_fabric,
    )
    agent_cfg = load_cfg_from_registry(args_cli.task, "dreamerv3_cfg_entry_point")

    # directory for finding the checkpoint
    log_root_path = os.path.join("logs", "dreamerv3", args_cli.task)
    log_root_path = os.path.abspath(log_root_path)

    # get checkpoint and make sure it exists
    if args_cli.checkpoint is None:
        checkpoint = "checkpoint.ckpt"
        checkpoint_path = get_checkpoint_path(log_root_path, ".*", checkpoint)
    else:
        checkpoint_path = args_cli.checkpoint
    if not os.path.exists(checkpoint_path):
        raise FileNotFoundError(f"Checkpoint not found: {checkpoint_path}")
    print(f"Loading checkpoint from: {checkpoint_path}")
    logdir = os.path.join(os.path.dirname(checkpoint_path), "play")

    # post-process agent configuration
    agent_cfg = process_dreamerv3_cfg(agent_cfg, args_cli.num_envs)  # type: ignore
    run_cfg = agent_cfg.run.update({"from_checkpoint": checkpoint_path})
    run_args = embodied.Config(
        **run_cfg,
        logdir=logdir,
        batch_steps=agent_cfg.batch_size * agent_cfg.batch_length,
    )

    # create isaac environment
    env = gym.make(args_cli.task, cfg=env_cfg)

    from omni.isaac.orbit.sim import SimulationContext

    sim = SimulationContext.instance()
    for _ in range(256):
        sim.render()

    # wrap around environment for DreamerV3
    env = EmbodiedEnvWrapper(
        env,
    )

    # configure the logger
    step = embodied.Counter()
    logger = embodied.Logger(
        step,
        [
            embodied.logger.TerminalOutput(agent_cfg.filter),
            embodied.logger.JSONLOutput(logdir, "metrics.jsonl"),
            # embodied.logger.JSONLOutput(logdir, "scores.jsonl", "episode/score"),
            # embodied.logger.TensorBoardOutput(logdir),
        ],
        1,
    )

    try:
        # create agent from dreamerv3
        agent = dreamerv3.Agent(env.obs_space, env.act_space, step, agent_cfg)

        # evaluate the agent
        embodied.run.eval_only(agent, env, logger, run_args)

    finally:
        # close the simulator
        env.close()


if __name__ == "__main__":
    # run the main function
    main()
    # close sim app
    simulation_app.close()
