from __future__ import annotations

from typing import TYPE_CHECKING

import torch
from omni.isaac.orbit.assets import Articulation, RigidObject
from omni.isaac.orbit.managers import SceneEntityCfg
from omni.isaac.orbit.managers.manager_base import ManagerTermBase
from omni.isaac.orbit.managers.manager_term_cfg import RandomizationTermCfg
from omni.isaac.orbit.terrains import TerrainImporter
from omni.isaac.orbit.utils.math import (
    quat_from_euler_xyz,
    random_orientation,
    sample_uniform,
)

if TYPE_CHECKING:
    from omni.isaac.orbit.envs import BaseEnv

from omni.isaac.orbit.assets import ArticulationData
from omni.isaac.orbit.envs.mdp.actions import BinaryJointPositionAction
from omni.isaac.orbit.sensors import FrameTransformer, FrameTransformerData


# TODO: This is currently hardcoded
def reset_peg_inside_gripper(
    env: BaseEnv,
    env_ids: torch.Tensor,
    pose_range: dict[str, tuple[float, float]],
    velocity_range: dict[str, tuple[float, float]],
    robot_position_range: dict[str, tuple[float, float]] = None,
    object_cfg: SceneEntityCfg = SceneEntityCfg("object"),
    robot_cfg: SceneEntityCfg = SceneEntityCfg("robot"),
):
    """Reset the asset root state to a random position and velocity uniformly within the given ranges.

    This function randomizes the root position and velocity of the asset.

    * It samples the root position from the given ranges and adds them to the default root position, before setting
      them into the physics simulation.
    * It samples the root orientation from the given ranges and sets them into the physics simulation.
    * It samples the root velocity from the given ranges and sets them into the physics simulation.

    The function takes a dictionary of position and velocity ranges for each axis and rotation. The keys of the
    dictionary are ``x``, ``y``, ``z``, ``roll``, ``pitch``, and ``yaw``. The values are tuples of the form
    ``(min, max)``. If the dictionary does not contain a key, the position or velocity is set to zero for that axis.
    """
    # # extract the used quantities (to enable type-hinting)
    # robot_asset: Articulation = env.scene[robot_cfg.name]
    # # object_asset: RigidObject | Articulation = env.scene[object_cfg.name]
    # # # # get default root state
    # # # root_states_robot = robot_asset.data.default_root_state[env_ids].clone()
    # # # root_states_object = object_asset.data.default_root_state[env_ids].clone()

    # # # Randomize joint positions
    # # # get default joint state
    # joint_pos = robot_asset.data.default_joint_pos[env_ids].clone()
    # joint_vel = robot_asset.data.default_joint_vel[env_ids].clone()

    # # # Mid-open gripper
    # # joint_pos[env_ids, -2:] = torch.tensor(
    # #     [0.015, 0.015], device=joint_pos.device
    # # ).repeat(len(env_ids), 1)
    # # joint_vel[env_ids, -2:] = torch.tensor(
    # #     [-0.2, -0.2], device=joint_pos.device
    # # ).repeat(len(env_ids), 1)

    # # # scale these values randomly
    # # # joint_pos += sample_uniform(
    # # #     *robot_position_range, joint_pos.shape, joint_pos.device
    # # # )
    # # # clamp joint pos to limits
    # # joint_pos_limits = robot_asset.data.soft_joint_pos_limits[env_ids]
    # # joint_pos = joint_pos.clamp_(joint_pos_limits[..., 0], joint_pos_limits[..., 1])
    # # # set into the physics simulation
    # robot_asset.write_joint_state_to_sim(joint_pos, joint_vel, env_ids=env_ids)

    # env.sim.step(False)

    # ee_tf_data: FrameTransformerData = env.scene["ee_frame"].data
    # object_data: ArticulationData = env.scene["object"].data

    # target_pos = ee_tf_data.target_pos_source[env_ids, 0]

    # extract the used quantities (to enable type-hinting)
    asset: RigidObject | Articulation = env.scene[object_cfg.name]
    # # get default root state
    # root_states = asset.data.default_root_state[env_ids].clone()

    # poses
    range_list = [
        pose_range.get(key, (0.0, 0.0))
        for key in ["x", "y", "z", "roll", "pitch", "yaw"]
    ]
    ranges = torch.tensor(range_list, device=asset.device)
    rand_samples = sample_uniform(
        ranges[:, 0], ranges[:, 1], (len(env_ids), 6), device=asset.device
    )

    positions = (
        # torch.tensor([0.4634, -0.0008, 0.3852], device=asset.device).repeat(
        #     len(env_ids), 1
        # ) +
        env.scene.env_origins[env_ids]
        + rand_samples[:, 0:3]
    )
    # positions = target_pos

    # print("target_pos", target_pos)
    orientations = quat_from_euler_xyz(
        rand_samples[:, 3], rand_samples[:, 4], rand_samples[:, 5]
    )

    # # velocities
    # range_list = [
    #     velocity_range.get(key, (0.0, 0.0))
    #     for key in ["x", "y", "z", "roll", "pitch", "yaw"]
    # ]
    # ranges = torch.tensor(range_list, device=asset.device)
    # rand_samples = sample_uniform(
    #     ranges[:, 0], ranges[:, 1], (len(env_ids), 6), device=asset.device
    # )

    # velocities = root_states[:, 7:13] + rand_samples

    # set into the physics simulation
    asset.write_root_pose_to_sim(
        torch.cat([positions, orientations], dim=-1), env_ids=env_ids
    )
    # asset.write_root_velocity_to_sim(velocities, env_ids=env_ids)
