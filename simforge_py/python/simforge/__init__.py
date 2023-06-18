from .simforge import *

# Directly expose contents of the shared module
__doc__ = simforge.__doc__
if hasattr(simforge, "__all__"):
    __all__ = simforge.__all__

# Hide the shared module from the module namespace for end users
__simforge_sys__ = simforge
del simforge
