"""No external checkpoints, devices, or GPU required."""

import os
import sys
import unittest
from types import SimpleNamespace
from unittest.mock import patch

from alice_server.asr import Recognizer
from alice_server.config import AsrCfg, load_config

try:
    import torch
    from alice_server.asr_weights import _DeferMatrixInit, _install_weights
except ModuleNotFoundError as exc:
    if exc.name != "torch":
        raise
    torch = None


@unittest.skipUnless(torch, "PyTorch is optional")
class DirectWeights(unittest.TestCase):
    def skeleton(self):
        with _DeferMatrixInit() as init:
            model = torch.nn.Module()
            model.encoder = torch.nn.Sequential(torch.nn.Linear(256, 256), torch.nn.Conv1d(256, 256, 1))
            model.head = torch.nn.Linear(256, 256)
        model._device = torch.device("cpu")
        model._dtype = torch.float32
        return model.eval(), init.deferred

    def source(self, model):
        torch.manual_seed(413)
        state = {k: torch.randn_like(t) for k, t in model.state_dict().items()}
        for k in state:
            if k.startswith("encoder."):
                state[k] = state[k].half()
        state["encoder.0.weight"][0, 0] = -0.0
        return state

    def test_exact_layers_and_small_values(self):
        model, deferred = self.skeleton()
        self.assertEqual(len(deferred), 3)
        source = self.source(model)
        ref, _ = self.skeleton()
        ref.load_state_dict(source)
        self.assertEqual(_install_weights(model, source.copy(), deferred), 2 * 2 * 65536)
        self.assertEqual(model.encoder[0].parametrizations.weight.original0.data_ptr(), source["encoder.0.weight"].data_ptr())
        self.assertTrue(torch.signbit(model.encoder[0].weight[0, 0]))
        x = torch.arange(256).float().reshape(1, 256)
        for y in (model, ref):
            self.assertEqual(y.head.weight.dtype, torch.float32)
            self.assertEqual(y.encoder[0].bias.dtype, torch.float32)

        def run(m):
            return m.head(m.encoder[1](m.encoder[0](x).unsqueeze(-1)).squeeze(-1))

        self.assertTrue(torch.equal(run(ref), run(model)))

    def test_rejects_partial_or_changed_checkpoint(self):
        for case in ("removed", "changed", "dtype", "deferred", "nan"):
            with self.subTest(case=case):
                model, deferred = self.skeleton()
                source = self.source(model)
                if case == "removed":
                    del source["head.weight"]
                if case == "changed":
                    source["encoder.0.weight"] = source["encoder.0.weight"][:2]
                if case == "dtype":
                    source["head.weight"] = source["head.weight"].to(torch.float64)
                if case == "deferred":
                    deferred.add(-1)
                if case == "nan":
                    source["encoder.0.weight"].view(torch.int16)[0, 0] = 0x7C01
                with self.assertRaises(ValueError):
                    _install_weights(model, source, deferred)

    def test_direct_gated_and_pristine_fallback(self):
        for scenario in ("enabled", "disabled", "missing", "warm", "both"):
            with self.subTest(scenario=scenario):
                cfg = AsrCfg(device="cpu", direct_weights=scenario != "disabled", compact_weights=True)
                rec = Recognizer(cfg)
                fake = SimpleNamespace(load_model=lambda *a, **kw: "original")
                calls = []

                def transcribe(_):
                    calls.append(rec._model)
                    if scenario == "warm" and rec._model == "direct":
                        raise ValueError("failed warmup")

                with (
                    patch.dict(sys.modules, gigaam=fake),
                    patch(
                        "alice_server.asr_weights.load_direct",
                        return_value=("direct", 44),
                        side_effect=OSError() if scenario in ("missing", "both") else None,
                    ) as load,
                    patch(
                        "alice_server.asr_weights.compact_encoder",
                        return_value=33,
                        side_effect=ValueError() if scenario == "both" else None,
                    ) as compact,
                    patch.object(rec, "_transcribe_gigaam", side_effect=transcribe),
                ):
                    rec._ensure_gigaam()
                    rec._ensure_gigaam()
                self.assertEqual(load.call_count, int(scenario != "disabled"))
                self.assertEqual(compact.call_count, int(scenario != "enabled"))
                self.assertEqual(
                    calls, ["direct", "original"] if scenario == "warm" else ["direct"] if scenario == "enabled" else ["original"]
                )
                self.assertTrue(rec.diagnostics()["local_ready"])

    def test_default_off(self):
        self.assertFalse(AsrCfg().direct_weights)
        with patch.dict(os.environ, ALICE_ASR_DIRECT_WEIGHTS="true"):
            self.assertTrue(load_config("config.example.toml").asr.direct_weights)
