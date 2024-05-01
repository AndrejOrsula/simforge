#!/usr/bin/env bash
set -e

# ROBOT=Franka
ROBOT=Kinova

TASK=Isaac-PegInHole-${ROBOT}-v0

/root/isaac_sim/python.sh /root/ws/omni.isaac.assembly_tasks/scripts/random_agent.py --experience /root/isaac_sim/apps/omni.isaac.sim.python.gym.camera.kit --task ${TASK} --num_envs 16
