from __future__ import annotations

import os

import gymnasium as gym  # noqa: F401
import toml

# Conveniences to other module directories via relative paths
ORBIT_ASSEMBLY_TASKS_EXT_DIR = os.path.abspath(
    os.path.join(os.path.dirname(__file__), "../../../")
)
"""Path to the extension source directory."""

ORBIT_ASSEMBLY_TASKS_METADATA = toml.load(
    os.path.join(ORBIT_ASSEMBLY_TASKS_EXT_DIR, "config", "extension.toml")
)
"""Extension metadata dictionary parsed from the extension.toml file."""

# Configure the module-level variables
__version__ = ORBIT_ASSEMBLY_TASKS_METADATA["package"]["version"]

##
# Register Gym environments.
##

from .utils import import_packages

# The blacklist is used to prevent importing configs from sub-packages
_BLACKLIST_PKGS = ["utils"]
# Import all configs in this package
import_packages(__name__, _BLACKLIST_PKGS)
