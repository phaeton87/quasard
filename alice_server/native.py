"""Select one implementation before the first connection is accepted."""
import os

ENGINE = os.getenv("KOLONKA_ENGINE", "rust")
if ENGINE == "rust":
    import kolonka_native as core

    if core.API_VERSION != 1 or not callable(getattr(core, "run", None)):
        raise RuntimeError("incompatible kolonka_native module")
elif ENGINE == "python":
    core = None
else:
    raise RuntimeError("KOLONKA_ENGINE must be python or rust")
