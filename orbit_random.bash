#!/usr/bin/env bash
set -e

/root/isaac_sim/python.sh /root/ws/omni.isaac.assembly_tasks/scripts/random_agent.py --experience /root/isaac_sim/apps/omni.isaac.sim.python.gym.camera.kit --task Isaac-PegInHole-Franka-v0 --num_envs 16
