# Copyright (c) 2022-2024, The ORBIT Project Developers.
# All rights reserved.
#
# SPDX-License-Identifier: BSD-3-Clause

"""Common functions that can be used to activate certain terminations.

The functions can be passed to the :class:`omni.isaac.orbit.managers.TerminationTermCfg` object to enable
the termination introduced by the function.
"""

from __future__ import annotations

import torch
from typing import TYPE_CHECKING

from omni.isaac.orbit.assets import Articulation, RigidObject
from omni.isaac.orbit.managers import SceneEntityCfg
from omni.isaac.orbit.sensors import ContactSensor

if TYPE_CHECKING:
    from omni.isaac.orbit.envs import RLTaskEnv
    from omni.isaac.orbit.managers.command_manager import CommandTerm


# TODO: This is hardcoded
#  pos_x=(0.5, 0.5),
#  pos_y=(0.0, 0.0),
#  pos_z=(-0.03, -0.03),
def distance_to_hole(
    env: RLTaskEnv,
    max_distance: float,
    object_cfg: SceneEntityCfg = SceneEntityCfg("object"),
) -> torch.Tensor:
    """Reward the agent for tracking the goal pose using tanh-kernel."""
    # extract the used quantities (to enable type-hinting)
    object: RigidObject = env.scene[object_cfg.name]

    # Object position: (num_envs, 3)
    cube_pos_w = object.data.root_pos_w

    # Target position: (num_envs, 3)
    hole_w = (
        torch.tensor([0.5, 0.0, -0.03], device=cube_pos_w.device).expand_as(cube_pos_w)
        + env.scene.env_origins
    )

    # Distance: (num_envs,)
    object_ee_distance = torch.norm(hole_w - cube_pos_w, dim=1)

    return object_ee_distance > max_distance
