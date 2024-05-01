# Copyright (c) 2022-2024, The ORBIT Project Developers.
# All rights reserved.
#
# SPDX-License-Identifier: BSD-3-Clause

import omni.isaac.orbit.sim as sim_utils
from omni.isaac.assembly_tasks.manipulation.peg_in_hole import mdp
from omni.isaac.assembly_tasks.manipulation.peg_in_hole.peg_in_hole_env_cfg import (
    PegInHoleEnvCfg,
)
from omni.isaac.orbit.assets import RigidObjectCfg
from omni.isaac.orbit.assets.articulation import ArticulationCfg
from omni.isaac.orbit.sensors import FrameTransformerCfg
from omni.isaac.orbit.sensors.frame_transformer.frame_transformer_cfg import OffsetCfg
from omni.isaac.orbit.sim.schemas.schemas_cfg import RigidBodyPropertiesCfg
from omni.isaac.orbit.sim.spawners.from_files.from_files_cfg import UsdFileCfg
from omni.isaac.orbit.utils import configclass
from omni.isaac.orbit.utils.assets import ISAAC_NUCLEUS_DIR

##
# Pre-defined configs
##
from omni.isaac.orbit.markers.config import FRAME_MARKER_CFG  # isort: skip
from omni.isaac.orbit_assets.kinova import KINOVA_JACO2_N7S300_CFG  # isort: skip


@configclass
class KinovaCubePegInHoleEnvCfg(PegInHoleEnvCfg):
    def __post_init__(self):
        # post init of parent
        super().__post_init__()

        # Set Kinova as robot
        self.scene.robot = KINOVA_JACO2_N7S300_CFG.replace(
            prim_path="{ENV_REGEX_NS}/Robot",
            init_state=ArticulationCfg.InitialStateCfg(
                joint_pos={
                    "j2n7s300_joint_1": 0.0,
                    "j2n7s300_joint_2": 2.76,
                    "j2n7s300_joint_3": 0.0,
                    "j2n7s300_joint_4": 2.0,
                    "j2n7s300_joint_5": 2.0,
                    "j2n7s300_joint_6": 0.0,
                    "j2n7s300_joint_7": 0.0,
                    "j2n7s300_joint_finger_[1-3]": 0.2,  # close: 1.2, open: 0.2
                    "j2n7s300_joint_finger_tip_[1-3]": 0.2,  # close: 1.2, open: 0.2
                },
            ),
        )
        self.scene.robot.spawn.activate_contact_sensors = True

        # Set actions for the specific robot type (kinova)
        self.actions.body_joint_pos = mdp.JointPositionActionCfg(
            asset_name="robot",
            joint_names=["j2n7s300_joint_[1-6]"],
            scale=0.5,
            use_default_offset=True,
        )
        self.actions.finger_joint_pos = mdp.BinaryJointPositionActionCfg(
            asset_name="robot",
            joint_names=[
                "j2n7s300_joint_finger_[1-3]",
                "j2n7s300_joint_finger_tip_[1-3]",
            ],
            open_command_expr={
                "j2n7s300_joint_finger_[1-3]": 0.2,
                "j2n7s300_joint_finger_tip_[1-3]": 0.2,
            },
            close_command_expr={
                "j2n7s300_joint_finger_[1-3]": 1.2,
                "j2n7s300_joint_finger_tip_[1-3]": 1.2,
            },
        )

        # Listens to the required transforms
        marker_cfg = FRAME_MARKER_CFG.copy()
        marker_cfg.markers["frame"].scale = (0.1, 0.1, 0.1)
        marker_cfg.prim_path = "/Visuals/FrameTransformer"
        self.scene.ee_frame = FrameTransformerCfg(
            prim_path="{ENV_REGEX_NS}/Robot/j2n7s300_link_base",
            debug_vis=False,
            visualizer_cfg=marker_cfg,
            target_frames=[
                FrameTransformerCfg.FrameCfg(
                    prim_path="{ENV_REGEX_NS}/Robot/j2n7s300_end_effector",
                    name="end_effector",
                    offset=OffsetCfg(
                        pos=[0.0, 0.0, 0.1034],
                    ),
                ),
            ],
        )


# @configclass
# class KinovaCubePegInHoleEnvCfg_PLAY(KinovaCubePegInHoleEnvCfg):
#     def __post_init__(self):
#         # post init of parent
#         super().__post_init__()
#         # make a smaller scene for play
#         self.scene.num_envs = 50
#         self.scene.env_spacing = 2.5
#         # disable randomization for play
#         self.observations.policy.enable_corruption = False
