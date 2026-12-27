# CPython signatures, imports and data for rust/bridge-compat/src/asr_weights.rs.
"""Хранение весов CPU GigaAM без изменения типа вычислений."""
import torch
from torch import nn
import kolonka_native as _rust
from kolonka_async import iterate as _rust_iter  # noqa: F401 - exported to Rust

class _ExactWeights(nn.Module):

    def right_inverse(self, weight):
        return _rust.run('asr_weights._ExactWeights_right_inverse', globals(), locals())

    def forward(self, stored):
        return _rust.run('asr_weights._ExactWeights_forward', globals(), locals())

def compact_encoder(model) -> int:
    """Только для готовой модели в режиме eval. Возвращает экономию в байтах."""
    return _rust.run('asr_weights.compact_encoder', globals(), locals())

class _DeferMatrixInit(torch.overrides.TorchFunctionMode):
    """Defer only large matrix initialization on the loader thread, until strict assignment."""

    def __init__(self):
        return _rust.run('asr_weights._DeferMatrixInit___init__', globals(), locals())

    def __torch_function__(self, func, types, args=(), kwargs=None):
        return _rust.run('asr_weights._DeferMatrixInit___torch_function__', globals(), locals())

class _LoadedWeights(_ExactWeights):
    """The initial parameter is storage only. Do not read its uninitialized bytes."""

    def __init__(self, initial):
        return _rust.run('asr_weights._LoadedWeights___init__', globals(), locals())

    def right_inverse(self, weight):
        return _rust.run('asr_weights._LoadedWeights_right_inverse', globals(), locals())

def _install_weights(model, state, deferred):
    return _rust.run('asr_weights._install_weights', globals(), locals())
_CHECKPOINT = 'f60c62fe45902d967000770a12f260de7c5ac4d4b8e5e852f1df8c548e3958b5'
_TOKENIZER = '828c12c991019eef952a960661f25a92d6ad279591e2ea466b4aeddf1d20a18a'

def load_direct():
    """Load the verified, already packed CPU checkpoint without building a second copy."""
    return _rust.run('asr_weights.load_direct', globals(), locals())
