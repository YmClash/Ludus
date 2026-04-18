# -*- coding: utf-8 -*-
"""
export_nnue.py — Export d'un modèle NNUE PyTorch vers le format binaire .ludus-nnue.

Format .ludus-nnue :
    [magic: b"NNUE"  4 octets]
    [H: u32                  ]  taille de l'accumulateur
    [ft_weights: 768*H f32   ]  row-major [feature → H]
    [ft_biases:  H f32       ]
    [n_head_layers: u32      ]
    pour chaque couche du head:
        [in:  u32]
        [out: u32]
        [weights: in*out f32 ]
        [biases:  out f32    ]

Usage :
    python src/export_nnue.py \\
        --checkpoint ../models/chess_nnue_best.pt \\
        --output ../models/chess_eval.ludus-nnue \\
        --H 64 \\
        --validate
"""

import argparse
import struct
import numpy as np

import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))


def export_nnue(model, output_path: str) -> None:
    """
    Serialize a NnueModel (from train_nnue.py) to a .ludus-nnue binary file.

    Args:
        model       : NnueModel instance (must be on CPU)
        output_path : destination file path
    """
    import torch
    model.eval()

    with open(output_path, "wb") as f:
        # Magic
        f.write(b"NNUE")

        # H (accumulator size)
        H = model.H
        f.write(struct.pack("<I", H))

        # FeatureTransformer
        ft_weight = model.ft.weight.detach().cpu().numpy()  # [H, 768]
        ft_bias   = model.ft.bias.detach().cpu().numpy()    # [H]
        # Transpose to [768, H] (feature-major, matches Rust indexing)
        ft_weight_T = ft_weight.T  # [768, H]
        f.write(ft_weight_T.astype("<f4").tobytes())  # 768*H f32
        f.write(ft_bias.astype("<f4").tobytes())      # H f32

        # Head layers
        head_layers = []
        for module in model.head:
            if hasattr(module, "weight"):  # Linear layers only
                head_layers.append(module)

        f.write(struct.pack("<I", len(head_layers)))

        for layer in head_layers:
            w = layer.weight.detach().cpu().numpy()  # [out, in]
            b = layer.bias.detach().cpu().numpy()    # [out]
            in_size, out_size = w.shape[1], w.shape[0]

            f.write(struct.pack("<I", in_size))
            f.write(struct.pack("<I", out_size))
            # Transpose to [in, out] row-major
            f.write(w.T.astype("<f4").tobytes())
            f.write(b.astype("<f4").tobytes())

    size_kb = Path(output_path).stat().st_size / 1024
    print(f"[ok] NNUE exporté : {output_path}  ({size_kb:.1f} KB)")


def validate_nnue(output_path: str, model) -> None:
    """Sanity check: parse the binary and compare a forward pass."""
    import torch
    print("[validate] Vérification du fichier .ludus-nnue ...")

    # Read back
    with open(output_path, "rb") as f:
        data = f.read()

    assert data[:4] == b"NNUE", "Magic bytes manquants"
    off = 4
    H = struct.unpack_from("<I", data, off)[0]; off += 4

    def read_f32(n):
        nonlocal off
        arr = np.frombuffer(data, dtype="<f4", count=n, offset=off).copy()
        off += n * 4
        return arr

    ft_w_flat = read_f32(768 * H)  # [768*H]
    ft_b      = read_f32(H)
    n_head    = struct.unpack_from("<I", data, off)[0]; off += 4

    head_layers = []
    for _ in range(n_head):
        in_s  = struct.unpack_from("<I", data, off)[0]; off += 4
        out_s = struct.unpack_from("<I", data, off)[0]; off += 4
        w     = read_f32(in_s * out_s).reshape(in_s, out_s)
        b     = read_f32(out_s)
        head_layers.append((w, b))

    # Forward pass simulation (numpy, mirrors nnue.rs)
    with torch.no_grad():
        board_feat = torch.zeros(1, 768)
        board_feat[0, 4 * 64 + 1 * 8 + 4] = 1.0   # wN at e2 (arbitrary)
        move_enc   = torch.tensor([[0.1, 0.5, 0.3, 0.5]])

        # PyTorch reference
        ref = model(board_feat, move_enc).item()

        # Numpy forward (matches Rust logic)
        # FT
        ft_w = ft_w_flat.reshape(768, H)
        acc = ft_b.copy()
        for i in range(768):
            if board_feat[0, i].item() != 0.0:
                acc += ft_w[i] * board_feat[0, i].item()
        acc = np.clip(acc, 0.0, 1.0)

        # Head
        x = np.concatenate([acc, move_enc[0].numpy()])
        for i, (w, b) in enumerate(head_layers):
            x = x @ w + b           # [in] × [in, out] + [out]
            if i < len(head_layers) - 1:
                x = np.maximum(x, 0.0)  # ReLU (not on last)

        numpy_out = x[0]

    delta = abs(ref - numpy_out)
    print(f"  PyTorch : {ref:.6f}")
    print(f"  Numpy   : {numpy_out:.6f}")
    print(f"  Delta   : {delta:.2e}")
    if delta < 1e-4:
        print("  [ok] Validation réussie ✅")
    else:
        print("  [warn] Delta élevé — vérifier la précision FP32")


def main():
    p = argparse.ArgumentParser(description="Export NNUE model → .ludus-nnue")
    p.add_argument("--checkpoint", required=True, help="Fichier .pt (checkpoint PyTorch)")
    p.add_argument("--output",     required=True, help="Fichier de sortie .ludus-nnue")
    p.add_argument("--H",          type=int, default=64, help="Taille accumulateur")
    p.add_argument("--validate",   action="store_true")
    args = p.parse_args()

    import torch
    from train_nnue import NnueModel

    model = NnueModel(H=args.H)
    model.load_state_dict(torch.load(args.checkpoint, map_location="cpu"))
    model.eval()

    export_nnue(model, args.output)
    if args.validate:
        validate_nnue(args.output, model)


if __name__ == "__main__":
    main()
