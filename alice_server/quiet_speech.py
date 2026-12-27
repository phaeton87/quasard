# CPython signatures, imports and data for rust/bridge-compat/src/quiet_speech.rs.
"""Acoustic evidence for low-level speech. One row per 32 ms of 16 kHz audio."""
import numpy as np
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust
_WINDOW = np.hanning(512).astype(np.float32)
_BINS = (0, 3, 6, 10, 16, 26, 40, 64, 100, 160)

def features(frames):
    return _rust.run('quiet_speech.features', globals(), locals())
_WEIGHTS = np.array((0.312598, 0.018796, 0.299892, -0.152837, -0.004682, -0.223551, -0.138368, 0.229574, -0.21725, 0.026038, 8.956754, -11.259137, 0.257741, -1.233913))

def supported(frames):
    """Reject pure tones and clicks before voting for a low-level voice."""
    return _rust.run('quiet_speech.supported', globals(), locals())

def continuous_tone(frames):
    """Recognize a sustained single carrier even when its frequency drifts."""
    return _rust.run('quiet_speech.continuous_tone', globals(), locals())

class QuietSpeech:
    """Independent gain and recurrent state for the quiet path of one utterance."""

    def __init__(self, silero, threshold):
        return _rust.run('quiet_speech.QuietSpeech___init__', globals(), locals())

    def detect(self, block):
        return _rust.run('quiet_speech.QuietSpeech_detect', globals(), locals())
