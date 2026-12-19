"""Хранение весов CPU GigaAM без изменения типа вычислений."""

import torch
from torch import nn


class _ExactWeights(nn.Module):
    def right_inverse(self, weight):
        # Один элемент в кортеже позволяет PyTorch хранить параметр другого типа.
        return (weight.half(),)

    def forward(self, stored):
        return stored.float()


def compact_encoder(model) -> int:
    """Только для готовой модели в режиме eval. Возвращает экономию в байтах."""
    if model.training or model._device.type != "cpu" or model._dtype != torch.float32:
        return 0

    saved = 0
    # Не меняем состав итератора, пока регистрируем модули параметризации.
    for layer in list(model.encoder.modules()):
        if type(layer) not in (nn.Linear, nn.Conv1d):
            continue
        weight = layer.weight.detach()
        if (weight.device.type != "cpu" or weight.dtype != torch.float32
                or weight.numel() < 65536 or not weight.is_contiguous()):
            continue
        # Проверяем исходные биты, включая знак нуля. Вычисления остаются FP32.
        bits = weight.view(torch.int32)
        if not torch.equal(bits, weight.half().float().view(torch.int32)):
            continue
        nn.utils.parametrize.register_parametrization(layer, "weight", _ExactWeights())
        if not torch.equal(bits, layer.weight.detach().view(torch.int32)):
            raise ValueError("GigaAM: веса слоя изменились при упаковке")
        saved += 2 * weight.numel()
    if model._dtype != torch.float32:
        raise ValueError("GigaAM: изменился тип входных данных")
    return saved


class _DeferMatrixInit(torch.overrides.TorchFunctionMode):
    """Defer only large matrix initialization on the loader thread, until strict assignment."""

    def __init__(self):
        super().__init__()
        self.deferred = set()

    def __torch_function__(self, func, types, args=(), kwargs=None):
        kwargs = kwargs or {}
        if func is nn.init.kaiming_uniform_:
            tensor = args[0] if args else kwargs["tensor"]
            if isinstance(tensor, nn.Parameter) and tensor.numel() >= 65536:
                self.deferred.add(id(tensor))
                return tensor
        return func(*args, **kwargs)


class _LoadedWeights(_ExactWeights):
    """The initial parameter is storage only. Do not read its uninitialized bytes."""

    def __init__(self, initial):
        super().__init__()
        self.initial = initial

    def right_inverse(self, weight):
        if self.initial is None:
            return super().right_inverse(weight)
        initial, self.initial = self.initial, None
        return (initial,)


def _install_weights(model, state, deferred):
    parameters = dict(model.named_parameters())
    if not deferred <= {id(p) for p in parameters.values()}:
        raise ValueError("Untracked GigaAM parameter")
    initial = model.state_dict()
    if initial.keys() != state.keys():
        raise ValueError("GigaAM state keys changed")
    for key, dst in initial.items():
        src = state[key]
        if (src.device.type != "cpu" or src.shape != dst.shape or not src.is_contiguous()
                or dst.dtype != torch.float32 or src.dtype not in (torch.float16, torch.float32)):
            raise ValueError("Unexpected GigaAM tensor")
    saved = 0
    for name, layer in list(model.encoder.named_modules()):
        if type(layer) not in (nn.Linear, nn.Conv1d) or layer.weight.numel() < 65536:
            continue
        key = f"encoder.{name}.weight"
        src = state[key]
        if src.dtype != torch.float16:
            continue
        # Exactly the same half values that the ordinary loader widens before
        # compact_encoder packs them back. Check all bits, including -0.
        if not torch.equal(src.view(torch.int16), src.float().half().view(torch.int16)):
            raise ValueError("Inexact GigaAM weight")
        nn.utils.parametrize.register_parametrization(layer, "weight", _LoadedWeights(src))
        state[f"encoder.{name}.parametrizations.weight.original0"] = state.pop(key)
        saved += 2 * src.numel()
    for key, dst in model.state_dict().items():
        state[key] = state[key].to(dtype=dst.dtype)
    model.load_state_dict(state, strict=True, assign=True)
    if (not saved or model._dtype != torch.float32 or model._device.type != "cpu"
            or any(id(p) in deferred for p in model.parameters())):
        raise ValueError("GigaAM direct assignment incomplete")
    return saved


_CHECKPOINT = "f60c62fe45902d967000770a12f260de7c5ac4d4b8e5e852f1df8c548e3958b5"
_TOKENIZER = "828c12c991019eef952a960661f25a92d6ad279591e2ea466b4aeddf1d20a18a"


def load_direct():
    """Load the verified, already packed CPU checkpoint without building a second copy."""
    import collections
    import hashlib
    import os
    from pathlib import Path
    import typing

    import gigaam
    import omegaconf

    name = "v3_e2e_rnnt"
    root = Path(gigaam._CACHE_DIR)
    tokenizer = root / f"{name}_tokenizer.model"
    with tokenizer.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != _TOKENIZER:
            raise ValueError("Different GigaAM tokenizer")
    with (root / f"{name}.ckpt").open("rb") as stream:
        before = os.fstat(stream.fileno())
        if hashlib.file_digest(stream, "sha256").hexdigest() != _CHECKPOINT:
            raise ValueError("Different GigaAM checkpoint")
        with torch.serialization.safe_globals([
            omegaconf.DictConfig, dict, typing.Any, collections.defaultdict, omegaconf.nodes.AnyNode,
            omegaconf.base.Metadata, omegaconf.base.ContainerMetadata,
        ]):
            checkpoint = torch.load(f"/proc/self/fd/{stream.fileno()}", map_location="cpu",
                                    mmap=True, weights_only=True)
        if os.fstat(stream.fileno()).st_ctime_ns != before.st_ctime_ns:
            raise ValueError("GigaAM checkpoint changed during loading")
    cfg = omegaconf.OmegaConf.create(checkpoint["cfg"])
    cfg.encoder.flash_attn = False
    cfg.decoding.model_path = str(tokenizer)
    with _DeferMatrixInit() as init:
        model = gigaam.GigaAMASR(cfg).eval()
    cfg.model_name = name
    saved = _install_weights(model, checkpoint["state_dict"], init.deferred)
    return model.eval(), saved
