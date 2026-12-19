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
