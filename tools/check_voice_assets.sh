#!/usr/bin/env bash
# SHA-256 of the CPU libraries and the verified Silero / GigaAM exports.
set -euo pipefail
case "$1" in
    wake)
        cd "$2"
        sha256sum --check --strict - <<'EOF'
85c4654de3acdeb99abab86eeb2a6e603927d37089597c0fcc33d8638dc2ccaf  libvosk.so
EOF
        ;;
    torch)
        cd "$2"
        sha256sum --check --strict - <<'EOF'
e6a83f2e578c5664705bea144076a769109f894b00726d0c8fb9f6a11755bffc  libc10.so
ff662e480ebabaa7c62e6905b8e57c21722b582d0b44fde60d98f12657b09112  libgomp.so.1
09fb71acf9debf4c5755f2c49522bfa80e580223be83d3f4e18744788d4be7db  libonnxruntime.so.1.22.0
28b3d3926e0674eda7dcdf26c27dfd05cb455d681d11cb84fdbf7e0df72f3f7b  libtorch.so
afe839bc112b41f97b82776675a0fc44425f7d755c58db700fe75efee0a36170  libtorch_cpu.so
EOF
        ;;
    tts)
        cd "$2"
        sha256sum --check --strict - <<'EOF'
440317bdbd97941444c695f32e531f118116c63db98a380c1c29e5394b0f48b1  accent.pt
ccc81537ee2ded1f0bdd0e8ae409e71443f40b49b744a6c3de4e8a0b1c935236  homo.pt
5689ae773fbe114f9cf91d7d597fad1db0a8c9ee4053f3df1532a43afb19af20  voice.pt
d69c828f741e82d18ee373d2f32adcef20a3d4fe2e1af06eb51b8f2d5fe46b6b  exceptions.json
c74f5e5de84e59df5d71b842a41c96b1e502f77993be1ac260b741612a8198d7  homo.json
194ad129c2961d6aab59e06b55406abb5b16d42afdf8d6b10d3c06b9aaeffc23  phrases.json
63a9c0719ccde3ffdb4ba4b12eedfbb9a289b7717b8fb1ef70ba3da407a6e96e  vocab.json
EOF
        ;;
    asr)
        cd "$2"
        sha256sum --check --strict - <<'EOF'
30946aeaf8c9c3349d13101e811b45e7eed39ef9996dc101636479869b302c79  decoder.pt
3bfe8767dbc0860d5de1f6573bc8da75bfa9e218b7b4f2be1ca30fbebc62413f  encoder.pt
c8829dcdf8b606891660372d6a88770e0b3b36ffa4f093da3e62ed427a8882ef  joint.pt
b4896facccfb3d29ca88b325eb7fcf829e74395fe778de11cc69881be8a37e12  config.json
EOF
        ;;
    *) exit 2 ;;
esac
