# Copyright (c) 2022-2024, The ORBIT Project Developers.
# All rights reserved.
#
# SPDX-License-Identifier: BSD-3-Clause


from __future__ import annotations

from dataclasses import MISSING

import omni.isaac.orbit.sim as sim_utils
import torch
from omni.isaac.orbit.assets import ArticulationCfg, AssetBaseCfg, RigidObjectCfg
from omni.isaac.orbit.envs import RLTaskEnvCfg
from omni.isaac.orbit.managers import CurriculumTermCfg as CurrTerm
from omni.isaac.orbit.managers import ObservationGroupCfg as ObsGroup
from omni.isaac.orbit.managers import ObservationTermCfg as ObsTerm
from omni.isaac.orbit.managers import RandomizationTermCfg as RandTerm
from omni.isaac.orbit.managers import RewardTermCfg as RewTerm
from omni.isaac.orbit.managers import SceneEntityCfg
from omni.isaac.orbit.managers import TerminationTermCfg as DoneTerm
from omni.isaac.orbit.scene import InteractiveSceneCfg
from omni.isaac.orbit.sensors.camera.camera_cfg import CameraCfg, PinholeCameraCfg
from omni.isaac.orbit.sensors.frame_transformer.frame_transformer_cfg import (
    FrameTransformerCfg,
)
from omni.isaac.orbit.sim.schemas.schemas_cfg import RigidBodyPropertiesCfg
from omni.isaac.orbit.sim.spawners.from_files.from_files_cfg import (
    GroundPlaneCfg,
    UsdFileCfg,
)
from omni.isaac.orbit.utils import configclass
from omni.isaac.orbit.utils.assets import ISAAC_NUCLEUS_DIR
from omni.isaac.orbit.sensors import ContactSensorCfg

from . import mdp

##
# Scene definition
##


@configclass
class ObjectTableSceneCfg(InteractiveSceneCfg):
    """Configuration for the peg_in_hole scene with a robot and a object.
    This is the abstract base implementation, the exact scene is defined in the derived classes
    which need to set the target object, robot and end-effector frames
    """

    # robots: will be populated by agent env cfg
    robot: ArticulationCfg = MISSING
    # end-effector sensor: will be populated by agent env cfg
    ee_frame: FrameTransformerCfg = MISSING

    # # plane
    # plane = AssetBaseCfg(
    #     prim_path="/World/GroundPlane",
    #     init_state=AssetBaseCfg.InitialStateCfg(pos=[0, 0, 0]),
    #     # init_state=AssetBaseCfg.InitialStateCfg(pos=[0, 0, -1.05]),
    #     spawn=GroundPlaneCfg(),
    # )

    # light
    light = AssetBaseCfg(
        prim_path="/World/light",
        spawn=sim_utils.DomeLightCfg(color=(1.0, 1.0, 1.0), intensity=1000.0),
    )

    # holes
    hole = AssetBaseCfg(
        prim_path="{ENV_REGEX_NS}/hole",
        init_state=AssetBaseCfg.InitialStateCfg(pos=[0.5, 0, -0.003], rot=[1, 0, 0, 0]),
        spawn=UsdFileCfg(
            usd_path=f"/root/ws/assets_known/meshes/peg_in_hole_module_hole.usdc",
            new_collision_props=sim_utils.CollisionPropertiesCfg(),
            visual_material=sim_utils.PreviewSurfaceCfg(
                diffuse_color=(0.18, 0.18, 0.18), metallic=0.0, roughness=0.4
            ),
        ),
    )

    # objects
    object = RigidObjectCfg(
        prim_path="{ENV_REGEX_NS}/object",
        init_state=RigidObjectCfg.InitialStateCfg(pos=[0.5, 0, 0.0], rot=[1, 0, 0, 0]),
        spawn=UsdFileCfg(
            usd_path=f"/root/ws/assets_known/meshes/peg_in_hole_module_peg.usdc",
            new_rigid_props=RigidBodyPropertiesCfg(
                solver_position_iteration_count=16,
                solver_velocity_iteration_count=2,
                max_angular_velocity=1000.0,
                max_linear_velocity=1000.0,
                max_depenetration_velocity=1.0,
                disable_gravity=False,
            ),
            new_mass_props=sim_utils.MassPropertiesCfg(mass=0.2),
            new_collision_props=sim_utils.CollisionPropertiesCfg(),
            visual_material=sim_utils.PreviewSurfaceCfg(
                diffuse_color=(0.05, 0.05, 0.8),
                metallic=0.0,
                roughness=0.6,
            ),
        ),
    )

    camera = CameraCfg(
        prim_path="{ENV_REGEX_NS}/camera",
        offset=CameraCfg.OffsetCfg(
            convention="opengl",
            # pos=(0.625, 0.0, 1.0),
            # rot=(0.70106, 0.0923, 0.0923, 0.70106),
            # pos=(0.7, 0.35, 0.75),
            # rot=(0.36758, 0.07044, 0.29688, 0.87851),
            # pos=(0.8, 0.0, 0.4),
            # rot=(0.65328, 0.2706, 0.2706, 0.65328),
            pos=(1.85, 0.0, 1.5),
            rot=(0.65328, 0.2706, 0.2706, 0.65328),
        ),
        width=128,
        height=128,
        # TODO: Revert to 25 Hz
        # update_period=0.04,
        update_period=0.0,
        data_types=[
            "rgb",
            # "distance_to_image_plane",
        ],
        spawn=sim_utils.PinholeCameraCfg(
            # focal_length=24.0,
            focal_length=100.0,
            horizontal_aperture=20.955,
            clipping_range=(0.01, 1.0e3),
        ),
    )

    contact_sensors = ContactSensorCfg(
        prim_path="{ENV_REGEX_NS}/Robot/.*",
    )


##
# MDP settings
##


@configclass
class CommandsCfg:
    """Command terms for the MDP."""

    # # TODO: Fix, this is currently hardocded
    # hole_pose = mdp.UniformPoseCommandCfg(
    #     class_type=mdp.UniformHolePoseCommand,
    #     asset_name="object",
    #     body_name="object",
    #     # Something really high as not to resample
    #     resampling_time_range=(1000000000.0, 1000000000.0),
    #     debug_vis=False,
    #     ranges=mdp.UniformPoseCommandCfg.Ranges(
    #         pos_x=(0.5, 0.5),
    #         pos_y=(0.0, 0.0),
    #         pos_z=(-0.03, -0.03),
    #         roll=(0.0, 0.0),
    #         pitch=(0.0, 0.0),
    #         yaw=(0.0, 0.0),
    #     ),
    # )

    # no commands for this MDP
    null = mdp.NullCommandCfg()


@configclass
class ActionsCfg:
    """Action specifications for the MDP."""

    # will be set by agent env cfg
    body_joint_pos: mdp.JointPositionActionCfg = MISSING
    finger_joint_pos: mdp.BinaryJointPositionActionCfg = MISSING


@configclass
class ObservationsCfg:
    """Observation specifications for the MDP."""

    @configclass
    class PolicyCfg(ObsGroup):
        """Observations for policy group."""

        rgb_image = ObsTerm(func=mdp.rgb_image)

        # joint_pos = ObsTerm(func=mdp.joint_pos_rel)
        # joint_vel = ObsTerm(func=mdp.joint_vel_rel)
        # object_position = ObsTerm(func=mdp.object_position_in_robot_root_frame)
        # target_object_position = ObsTerm(
        #     func=mdp.generated_commands, params={"command_name": "hole_pose"}
        # )
        # actions = ObsTerm(func=mdp.last_action)

        def __post_init__(self):
            self.enable_corruption = True
            self.concatenate_terms = True

    # observation groups
    policy: PolicyCfg = PolicyCfg()


@configclass
class RandomizationCfg:
    """Configuration for randomization."""

    reset_all = RandTerm(func=mdp.reset_scene_to_default, mode="reset")

    reset_object_position = RandTerm(
        func=mdp.reset_peg_inside_gripper,
        mode="reset",
        params={
            "pose_range": {
                # "x": (-0.4, 0.2),
                # "y": (-0.25, 0.25),
                # "z": (0.0, 0.0),
                # "yaw": (-3.14, 3.14),
                # "x": (0.4850 - 0.001, 0.4850 + 0.001),
                # "y": (0.0, 0.0),
                # "z": (0.3575 - 0.001, 0.3575 + 0.001),
                # "roll": (-1 * torch.pi / 32, 1 * torch.pi / 32),
                # "pitch": (-4 * torch.pi / 12, -2 * torch.pi / 12),
                # "yaw": (-1 * torch.pi / 32, 1 * torch.pi / 32),
                "x": (0.4, 0.5),
                "y": (-0.1, 0.1),
                "z": (0.0, 0.0),
                "yaw": (-3.14, 3.14),
            },
            "velocity_range": {},
            # "asset_cfg": SceneEntityCfg("object", body_names="object"),
        },
    )


@configclass
class RewardsCfg:
    """Reward terms for the MDP."""

    reaching_object0 = RewTerm(
        func=mdp.object_ee_distance, params={"std": 0.5}, weight=2.0
    )
    reaching_object1 = RewTerm(
        func=mdp.object_ee_distance, params={"std": 0.25}, weight=4.0
    )
    reaching_object2 = RewTerm(
        func=mdp.object_ee_distance, params={"std": 0.1}, weight=8.0
    )
    reaching_object3 = RewTerm(
        func=mdp.object_ee_distance, params={"std": 0.075}, weight=16.0
    )
    reaching_object4 = RewTerm(
        func=mdp.object_ee_distance, params={"std": 0.05}, weight=64.0
    )

    object_goal_tracking0 = RewTerm(
        func=mdp.peg_to_hole_distance,
        params={"std": 0.25},
        weight=8.0,
    )
    object_goal_tracking1 = RewTerm(
        func=mdp.peg_to_hole_distance,
        params={"std": 0.1},
        weight=16.0,
    )
    object_goal_tracking2 = RewTerm(
        func=mdp.peg_to_hole_distance,
        params={"std": 0.05},
        weight=32.0,
    )
    object_goal_tracking3 = RewTerm(
        func=mdp.peg_to_hole_distance,
        params={"std": 0.03},
        weight=64.0,
    )
    object_goal_tracking4 = RewTerm(
        func=mdp.peg_to_hole_distance,
        params={"std": 0.02},
        weight=256.0,
    )
    object_goal_tracking5 = RewTerm(
        func=mdp.peg_to_hole_distance,
        params={"std": 0.01},
        weight=1024.0,
    )
    object_goal_tracking6 = RewTerm(
        func=mdp.peg_to_hole_distance,
        params={"std": 0.005},
        weight=2048.0,
    )
    object_goal_tracking7 = RewTerm(
        func=mdp.peg_to_hole_distance,
        params={"std": 0.002},
        weight=4096.0,
    )

    undesired_contacts = RewTerm(
        func=mdp.undesired_contacts,
        params={
            "sensor_cfg": SceneEntityCfg(
                "contact_sensors",
                # TODO: Make generic to robot
                # body_names=[".*link.*", ".*_hand"]
                body_names=[".*link.*"],
            ),
            "threshold": 1.0,
        },
        weight=-16.0,
    )

    # object_contacts = RewTerm(
    #     func=mdp.undesired_contacts,
    #     params={
    #         "sensor_cfg": SceneEntityCfg("contact_sensors", body_names=[".*finger.*"]),
    #         "threshold": 0.25,
    #     },
    #     weight=10.0,
    # )

    # action penalty
    action_rate = RewTerm(func=mdp.action_rate_l2, weight=-2e-4)
    joint_vel = RewTerm(
        func=mdp.joint_vel_l2,
        weight=-2e-3,
        params={"asset_cfg": SceneEntityCfg("robot")},
    )


@configclass
class TerminationsCfg:
    """Termination terms for the MDP."""

    time_out = DoneTerm(func=mdp.time_out, time_out=True)

    # object_dropping = DoneTerm(
    #     func=mdp.base_height,
    #     params={"minimum_height": -0.05, "asset_cfg": SceneEntityCfg("object")},
    # )

    object_dropping = DoneTerm(
        func=mdp.distance_to_hole,
        params={"max_distance": 1.5},
    )


@configclass
class CurriculumCfg:
    """Curriculum terms for the MDP."""

    # action_rate = CurrTerm(
    #     func=mdp.modify_reward_weight,
    #     params={"term_name": "action_rate", "weight": -1e-1, "num_steps": 10000000},
    # )

    # joint_vel = CurrTerm(
    #     func=mdp.modify_reward_weight,
    #     params={"term_name": "joint_vel", "weight": -1e-1, "num_steps": 10000000},
    # )

    pass


##
# Environment configuration
##


@configclass
class PegInHoleEnvCfg(RLTaskEnvCfg):
    """Configuration for the peg_in_holeing environment."""

    # Scene settings
    scene: ObjectTableSceneCfg = ObjectTableSceneCfg(num_envs=64, env_spacing=1.5)
    # Basic settings
    observations: ObservationsCfg = ObservationsCfg()
    actions: ActionsCfg = ActionsCfg()
    commands: CommandsCfg = CommandsCfg()
    # MDP settings
    rewards: RewardsCfg = RewardsCfg()
    terminations: TerminationsCfg = TerminationsCfg()
    randomization: RandomizationCfg = RandomizationCfg()
    curriculum: CurriculumCfg = CurriculumCfg()

    def __post_init__(self):
        """Post initialization."""

        # general settings
        self.decimation = 1
        self.episode_length_s = 10.0

        # simulation settings
        self.sim.dt = 1.0 / 100.0

        self.viewer.eye = (2.0, 2.0, 2.0)

        self.sim.physx.bounce_threshold_velocity = 0.01
        self.sim.physx.gpu_found_lost_aggregate_pairs_capacity = 1024 * 1024 * 16
        self.sim.physx.gpu_total_aggregate_pairs_capacity = 64 * 1024
        self.sim.physx.friction_correlation_distance = 0.001
