# -*- coding: utf-8 -*-
"""
train.py — Boucle d'entraînement du modèle ChessEval.

Usage :
    python src/train.py --pgn data/lichess_db_2024-01.pgn.zst

Options complètes :
    python src/train.py --help
"""

import argparse
import os
import sys
import time
from pathlib import Path

import torch
import torch.nn as nn
from torch.utils.data import DataLoader, random_split

sys.path.insert(0, str(Path(__file__).parent))

from dataset import LichessDataset, LichessDatasetInMemory
from model import build_model
from export import export_onnx
from visualize import generate_all


# ─── Configuration par défaut ────────────────────────────────────────────────

DEFAULTS = {
    "model_variant": "simple",     # "simple" | "bn"
    "min_elo":       1800,         # ELO minimum pour filtrer les parties
    "neg_per_pos":   3,            # Coups négatifs par position
    "max_games":     None,         # None = toutes les parties
    "skip_opening":  10,           # Ignorer les N premiers demi-coups
    "max_ply":       120,          # Ignorer après N demi-coups
    "batch_size":    512,
    "lr":            1e-3,
    "epochs":        10,
    "val_split":     0.05,         # 5% validation
    "in_memory":     False,        # Charger tout en RAM (petit dataset)
    "save_dir":      "../models",
    "log_every":     200,          # log tous les N batches
}


# ─── Training ────────────────────────────────────────────────────────────────

def train(args: argparse.Namespace):
    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    print(f"[device] {device}")

    # ── Dataset ──────────────────────────────────────────────────────────────
    ds_kwargs = dict(
        min_elo=args.min_elo,
        neg_per_pos=args.neg_per_pos,
        max_games=args.max_games,
        skip_opening=args.skip_opening,
        max_ply=args.max_ply,
    )

    if args.in_memory:
        dataset = LichessDatasetInMemory(args.pgn, **ds_kwargs)
        val_size = max(1, int(len(dataset) * args.val_split))
        train_ds, val_ds = random_split(dataset, [len(dataset) - val_size, val_size])
        train_loader = DataLoader(train_ds, batch_size=args.batch_size, shuffle=True, num_workers=0)
        val_loader   = DataLoader(val_ds,   batch_size=args.batch_size, shuffle=False, num_workers=0)
    else:
        # Mode streaming : pas de validation formelle (on logge la loss de train)
        dataset     = LichessDataset(args.pgn, **ds_kwargs)
        train_loader = DataLoader(dataset, batch_size=args.batch_size, num_workers=0)
        val_loader   = None

    # ── Modèle ───────────────────────────────────────────────────────────────
    model = build_model(args.model_variant).to(device)
    n_params = sum(p.numel() for p in model.parameters())
    print(f"[model] '{args.model_variant}' — {n_params:,} parametres")

    optimizer = torch.optim.Adam(model.parameters(), lr=args.lr)
    scheduler = torch.optim.lr_scheduler.ReduceLROnPlateau(optimizer, patience=2, factor=0.5)
    criterion = nn.BCEWithLogitsLoss()

    # ── Boucle d'entrainement ─────────────────────────────────────────────────
    save_dir = Path(args.save_dir)
    save_dir.mkdir(parents=True, exist_ok=True)
    best_loss = float("inf")

    # Historique pour les visualisations
    history: dict = {
        "batch_losses": [],
        "epoch_train":  [],
        "epoch_val":    [],
        "lr_history":   [],
    }

    for epoch in range(1, args.epochs + 1):
        model.train()
        total_loss   = 0.0
        n_batches    = 0
        batch_log    = []   # losses de chaque batch de cet epoch
        t0 = time.time()

        for batch_idx, (x, y) in enumerate(train_loader):
            x, y = x.to(device), y.to(device)

            optimizer.zero_grad()
            pred = model(x)
            loss = criterion(pred, y)
            loss.backward()
            nn.utils.clip_grad_norm_(model.parameters(), max_norm=1.0)
            optimizer.step()

            total_loss += loss.item()
            batch_log.append(loss.item())
            n_batches  += 1

            if batch_idx % args.log_every == 0 and batch_idx > 0:
                avg = total_loss / n_batches
                elapsed = time.time() - t0
                print(
                    f"  Epoch {epoch}/{args.epochs}  "
                    f"batch {batch_idx}  "
                    f"loss={avg:.4f}  "
                    f"({elapsed:.0f}s)"
                )

        avg_train = total_loss / max(n_batches, 1)
        history["batch_losses"].append(batch_log)
        history["epoch_train"].append(avg_train)
        history["lr_history"].append(optimizer.param_groups[0]["lr"])

        # ── Validation ───────────────────────────────────────────────────────
        if val_loader is not None:
            model.eval()
            val_loss = 0.0
            n_val = 0
            with torch.no_grad():
                for x, y in val_loader:
                    x, y = x.to(device), y.to(device)
                    val_loss += criterion(model(x), y).item()
                    n_val += 1
            avg_val = val_loss / max(n_val, 1)
            history["epoch_val"].append(avg_val)
            scheduler.step(avg_val)
            print(f"Epoch {epoch}/{args.epochs} — train={avg_train:.4f}  val={avg_val:.4f}")
            monitor = avg_val
        else:
            scheduler.step(avg_train)
            print(f"Epoch {epoch}/{args.epochs} — train={avg_train:.4f}")
            monitor = avg_train

        # ── Sauvegarde ───────────────────────────────────────────────────────
        ckpt_path = save_dir / f"chess_eval_epoch{epoch}.pt"
        torch.save(model.state_dict(), ckpt_path)

        if monitor < best_loss:
            best_loss = monitor
            best_path = save_dir / "chess_eval_best.pt"
            torch.save(model.state_dict(), best_path)
            print(f"  [best] Meilleur modele sauvegarde -> {best_path}")

        # Sauvegarde intermediaire de l'historique
        import json
        hist_path = save_dir / "training_history.json"
        with open(hist_path, "w", encoding="utf-8") as f:
            json.dump(history, f)

    # ── Export ONNX ───────────────────────────────────────────────────────────
    print("\n[export] Export ONNX ...")
    model.load_state_dict(torch.load(save_dir / "chess_eval_best.pt", map_location="cpu"))
    onnx_path = save_dir / "chess_eval.onnx"
    export_onnx(model.cpu(), str(onnx_path))
    print(f"  -> {onnx_path}")

    # ── Visualisations ────────────────────────────────────────────────────────
    print("\n[viz] Generation des graphiques ...")
    generate_all(
        history_path    = str(save_dir / "training_history.json"),
        checkpoint_path = str(save_dir / "chess_eval_best.pt"),
        model_variant   = args.model_variant,
        output_dir      = str(save_dir),
    )
    print("\n[done] Entrainement termine !")
    print(f"  Graphiques : {save_dir}/training_curves.png")
    print(f"               {save_dir}/architecture.png")
    print(f"               {save_dir}/weight_distributions.png")


# ─── CLI ─────────────────────────────────────────────────────────────────────

def parse_args() -> argparse.Namespace:
    p = argparse.ArgumentParser(description="Entraîne le modèle ChessEval sur des parties Lichess")
    p.add_argument("--pgn",           required=True,  help="Fichier PGN (.pgn, .bz2, ou .zst)")
    p.add_argument("--model",         dest="model_variant", default=DEFAULTS["model_variant"], choices=["simple","bn"])
    p.add_argument("--min-elo",       type=int,       default=DEFAULTS["min_elo"])
    p.add_argument("--neg-per-pos",   type=int,       default=DEFAULTS["neg_per_pos"])
    p.add_argument("--max-games",     type=int,       default=DEFAULTS["max_games"])
    p.add_argument("--skip-opening",  type=int,       default=DEFAULTS["skip_opening"])
    p.add_argument("--max-ply",       type=int,       default=DEFAULTS["max_ply"])
    p.add_argument("--batch-size",    type=int,       default=DEFAULTS["batch_size"])
    p.add_argument("--lr",            type=float,     default=DEFAULTS["lr"])
    p.add_argument("--epochs",        type=int,       default=DEFAULTS["epochs"])
    p.add_argument("--val-split",     type=float,     default=DEFAULTS["val_split"])
    p.add_argument("--in-memory",     action="store_true", default=DEFAULTS["in_memory"])
    p.add_argument("--save-dir",      default=DEFAULTS["save_dir"])
    p.add_argument("--log-every",     type=int,       default=DEFAULTS["log_every"])
    return p.parse_args()


if __name__ == "__main__":
    train(parse_args())
