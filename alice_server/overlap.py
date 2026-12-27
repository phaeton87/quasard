# CPython signatures, imports and data for rust/bridge-compat/src/overlap.rs.
"""Local interference reduction for a single voice request, mono PCM at 16 kHz."""
import numpy as np  # noqa: F401 - exported to Rust
import kolonka_native as _rust

def _make_remove_echo_spectrum_of(_env):

    def spectrum_of(a):
        return _rust.run('overlap.remove_echo_spectrum_of', globals(), locals(), _env)
    return spectrum_of

def _make_remove_echo_energy(_env):

    def energy(a):
        return _rust.run('overlap.remove_echo_energy', globals(), locals(), _env)
    return energy
RATE = 16000
MAX_REFERENCE = 20 * RATE
MAX_INPUT = 10 * RATE

def append_speech(previous, pcm, rate):
    """Keep the beginning of a queued reply, including pauses between sentences."""
    return _rust.run('overlap.append_speech', globals(), locals())

def remove_echo(pcm, reference):
    """Match an arbitrary playback offset before VAD trimming. None means no match."""
    return _rust.run('overlap.remove_echo', globals(), locals())

def reduce_music(pcm):
    """Attenuate sustained notes, preserving short consonants and onset timing."""
    return _rust.run('overlap.reduce_music', globals(), locals())

def clean(pcm, reference, playing):
    return _rust.run('overlap.clean', globals(), locals())
