"""Synthetic CPU weights and recognizer startup. Never load external models."""
import os
import sys
import unittest
from types import SimpleNamespace
from unittest.mock import Mock, patch

from alice_server.asr import Recognizer
from alice_server.config import AsrCfg, load_config

try:
    import torch
    from alice_server.asr_weights import compact_encoder
except ModuleNotFoundError as exc:
    if exc.name != "torch":
        raise
    torch = None


@unittest.skipUnless(torch, "PyTorch is optional for cloud-only installs")
class CompactEncoderTests(unittest.TestCase):
    def model(self):
        layers = torch.nn.Sequential(
            torch.nn.Linear(256, 256), torch.nn.Conv1d(256, 256, 1), torch.nn.Linear(256, 256),
            torch.nn.Linear(2, 2), torch.nn.Linear(256, 256, dtype=torch.float64),
        ).eval()
        with torch.no_grad():
            for layer in layers:
                layer.weight.copy_(layer.weight.half().float())
            layers[0].weight[0, 0] = -0.0
            layers[2].weight[0, 0] = 1.000001
        return SimpleNamespace(training=False, _device=torch.device("cpu"), _dtype=torch.float32, encoder=layers)

    def test_only_exact_weights_change_storage_without_changing_outputs(self):
        model = self.model()
        before = [m.weight.detach().clone() for m in model.encoder]
        x = torch.arange(512, dtype=torch.float32).reshape(2, 256)
        linear, conv = model.encoder[:2]
        with torch.inference_mode():
            expected = (linear(x), conv(x.unsqueeze(0).transpose(1, 2)))
        self.assertEqual(compact_encoder(model), 2 * 2 * 65536)
        for source, layer in zip(before, model.encoder):
            self.assertEqual(layer.weight.dtype, source.dtype)
            self.assertTrue(torch.equal(layer.weight.view(torch.uint8), source.view(torch.uint8)))
        for layer in (linear, conv):
            self.assertEqual(layer.parametrizations.weight.original0.dtype, torch.float16)
        for layer in model.encoder[2:]:
            self.assertFalse(torch.nn.utils.parametrize.is_parametrized(layer))
        with torch.inference_mode():
            self.assertTrue(torch.equal(expected[0], linear(x)))
            self.assertTrue(torch.equal(expected[1], conv(x.unsqueeze(0).transpose(1, 2))))
        self.assertEqual(compact_encoder(model), 0)

    def test_skip_training_cuda_and_other_dtypes(self):
        model = self.model()
        for name, value in (("training", True), ("_device", torch.device("cuda")), ("_dtype", torch.float16)):
            with patch.object(model, name, value):
                self.assertEqual(compact_encoder(model), 0)

    def start(self, cfg, warm=None, pack=None):
        rec = Recognizer(cfg)
        restore = Mock(side_effect=[object(), object()])
        with patch.dict(sys.modules, gigaam=SimpleNamespace(load_model=restore)), \
                patch.object(rec, "_transcribe_gigaam", side_effect=warm) as transcribe, \
                patch("alice_server.asr_weights.compact_encoder", return_value=123, side_effect=pack) as compact:
            rec._ensure_gigaam()
            rec._ensure_gigaam()
        self.assertTrue(rec.diagnostics()["local_ready"])
        return restore, transcribe, compact

    def test_unsupported_or_disabled_keeps_original_loader(self):
        for cfg in (AsrCfg(device="cpu"), AsrCfg(device="cuda", compact_weights=True),
                    AsrCfg(device="cpu", model="different", compact_weights=True)):
            restore, warm, pack = self.start(cfg)
            restore.assert_called_once()
            warm.assert_called_once()
            pack.assert_not_called()

    def test_cloud_fallback_uses_its_local_model(self):
        cfg = AsrCfg(engine="openai", model="cloud", device="cpu", compact_weights=True)
        restore, warm, pack = self.start(cfg)
        restore.assert_called_once_with(cfg.local_model, device="cpu")
        pack.assert_called_once()
        warm.assert_called_once()

    def test_pack_or_warmup_error_reloads_pristine_model_once(self):
        cfg = AsrCfg(device="cpu", compact_weights=True)
        for kwargs in (dict(warm=[RuntimeError(), ""]), dict(pack=RuntimeError())):
            with self.assertLogs("asr", level="WARNING"):
                restore, warm, pack = self.start(cfg, **kwargs)
            self.assertEqual(restore.call_count, 2)
            pack.assert_called_once()
            self.assertEqual(warm.call_count, 1 if "pack" in kwargs else 2)
        with self.assertLogs("asr", level="WARNING"), self.assertRaisesRegex(ValueError, "broken"):
            self.start(cfg, warm=[RuntimeError(), ValueError("broken")])

    def test_config_override(self):
        for value, expected in (("false", False), ("true", True)):
            with patch.dict(os.environ, ALICE_ASR_COMPACT_WEIGHTS=value):
                self.assertIs(load_config("config.example.toml").asr.compact_weights, expected)
