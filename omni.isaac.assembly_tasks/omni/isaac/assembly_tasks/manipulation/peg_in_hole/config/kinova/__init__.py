# Copyright (c) 2022-2024, The ORBIT Project Developers.
# All rights reserved.
#
# SPDX-License-Identifier: BSD-3-Clause


import gymnasium as gym

from . import agents, ik_abs_env_cfg, ik_rel_env_cfg, joint_pos_env_cfg

##
# Register Gym environments.
##

##
# Joint Position Control
##

gym.register(
    id="Isaac-PegInHole-Kinova-v0",
    entry_point="omni.isaac.orbit.envs:RLTaskEnv",
    kwargs={
        "env_cfg_entry_point": joint_pos_env_cfg.KinovaCubePegInHoleEnvCfg,
        "rl_games_cfg_entry_point": f"{agents.__name__}:rl_games_ppo_cfg.yaml",
        "rsl_rl_cfg_entry_point": agents.rsl_rl_cfg.PegInHoleCubePPORunnerCfg,
        "sb3_cfg_entry_point": f"{agents.__name__}:sb3_ppo_cfg.yaml",
        "skrl_cfg_entry_point": f"{agents.__name__}:skrl_ppo_cfg.yaml",
        "dreamerv3_cfg_entry_point": f"{agents.__name__}:dreamerv3_cfg.yaml",
    },
    disable_env_checker=True,
)

# gym.register(
#     id="Isaac-PegInHole-Kinova-Play-v0",
#     entry_point="omni.isaac.orbit.envs:RLTaskEnv",
#     kwargs={
#         "env_cfg_entry_point": joint_pos_env_cfg.KinovaCubePegInHoleEnvCfg_PLAY,
#         "rl_games_cfg_entry_point": f"{agents.__name__}:rl_games_ppo_cfg.yaml",
#         "rsl_rl_cfg_entry_point": agents.rsl_rl_cfg.PegInHoleCubePPORunnerCfg,
#         "sb3_cfg_entry_point": f"{agents.__name__}:sb3_ppo_cfg.yaml",
#         "skrl_cfg_entry_point": f"{agents.__name__}:skrl_ppo_cfg.yaml",
# "dreamerv3_cfg_entry_point": f"{agents.__name__}:dreamerv3_cfg.yaml",
#     },
#     disable_env_checker=True,
# )

# ##
# # Inverse Kinematics - Absolute Pose Control
# ##

# gym.register(
#     id="Isaac-PegInHole-Kinova-IK-Abs-v0",
#     entry_point="omni.isaac.orbit.envs:RLTaskEnv",
#     kwargs={
#         "env_cfg_entry_point": ik_abs_env_cfg.KinovaCubePegInHoleEnvCfg,
#         "rl_games_cfg_entry_point": f"{agents.__name__}:rl_games_ppo_cfg.yaml",
#         "rsl_rl_cfg_entry_point": agents.rsl_rl_cfg.PegInHoleCubePPORunnerCfg,
#         "sb3_cfg_entry_point": f"{agents.__name__}:sb3_ppo_cfg.yaml",
#         "skrl_cfg_entry_point": f"{agents.__name__}:skrl_ppo_cfg.yaml",
#         "dreamerv3_cfg_entry_point": f"{agents.__name__}:dreamerv3_cfg.yaml",
#     },
#     disable_env_checker=True,
# )

# # gym.register(
# #     id="Isaac-PegInHole-Kinova-IK-Abs-Play-v0",
# #     entry_point="omni.isaac.orbit.envs:RLTaskEnv",
# #     kwargs={
# #         "env_cfg_entry_point": ik_abs_env_cfg.KinovaCubePegInHoleEnvCfg_PLAY,
# #         "rl_games_cfg_entry_point": f"{agents.__name__}:rl_games_ppo_cfg.yaml",
# #         "rsl_rl_cfg_entry_point": agents.rsl_rl_cfg.PegInHoleCubePPORunnerCfg,
# #         "sb3_cfg_entry_point": f"{agents.__name__}:sb3_ppo_cfg.yaml",
# #         "skrl_cfg_entry_point": f"{agents.__name__}:skrl_ppo_cfg.yaml",
# # "dreamerv3_cfg_entry_point": f"{agents.__name__}:dreamerv3_cfg.yaml",
# #     },
# #     disable_env_checker=True,
# # )

# ##
# # Inverse Kinematics - Relative Pose Control
# ##

# gym.register(
#     id="Isaac-PegInHole-Kinova-IK-Rel-v0",
#     entry_point="omni.isaac.orbit.envs:RLTaskEnv",
#     kwargs={
#         "env_cfg_entry_point": ik_rel_env_cfg.KinovaCubePegInHoleEnvCfg,
#         "rl_games_cfg_entry_point": f"{agents.__name__}:rl_games_ppo_cfg.yaml",
#         "rsl_rl_cfg_entry_point": agents.rsl_rl_cfg.PegInHoleCubePPORunnerCfg,
#         "sb3_cfg_entry_point": f"{agents.__name__}:sb3_ppo_cfg.yaml",
#         "skrl_cfg_entry_point": f"{agents.__name__}:skrl_ppo_cfg.yaml",
#         "dreamerv3_cfg_entry_point": f"{agents.__name__}:dreamerv3_cfg.yaml",
#     },
#     disable_env_checker=True,
# )

# # gym.register(
# #     id="Isaac-PegInHole-Kinova-IK-Rel-Play-v0",
# #     entry_point="omni.isaac.orbit.envs:RLTaskEnv",
# #     kwargs={
# #         "env_cfg_entry_point": ik_rel_env_cfg.KinovaCubePegInHoleEnvCfg_PLAY,
# #         "rl_games_cfg_entry_point": f"{agents.__name__}:rl_games_ppo_cfg.yaml",
# #         "rsl_rl_cfg_entry_point": agents.rsl_rl_cfg.PegInHoleCubePPORunnerCfg,
# #         "sb3_cfg_entry_point": f"{agents.__name__}:sb3_ppo_cfg.yaml",
# #         "skrl_cfg_entry_point": f"{agents.__name__}:skrl_ppo_cfg.yaml",
# # "dreamerv3_cfg_entry_point": f"{agents.__name__}:dreamerv3_cfg.yaml",
# #     },
# #     disable_env_checker=True,
# # )
