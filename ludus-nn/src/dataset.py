# -*- coding: utf-8 -*-
"""
dataset.py — Pipeline de données Lichess PGN → PyTorch Dataset

Stratégie d'apprentissage (Imitation Learning pondérée par outcome) :
  - Pour chaque position dans une partie de joueur fort (ELO > min_elo) :
    - Le coup joué = label +1.0 si le joueur a gagné, +0.5 si draw, 0.0 si perdu
    - N coups aléatoires parmi les légaux = label 0.0 (ou -1.0 selon le mode)
  - Résultat : le modèle apprend à imiter les bons joueurs pondérés par le résultat

Formats supportés : .pgn, .pgn.bz2, .pgn.zst (téléchargements Lichess)
"""

import bz2
import io
import random
import chess
import chess.pgn
import numpy as np
import torch
from torch.utils.data import Dataset, IterableDataset
from pathlib import Path
from typing import Iterator, Optional
from tqdm import tqdm

from encode import encode_sample


# ─── Helpers ─────────────────────────────────────────────────────────────────

def open_pgn(path: str | Path):
    """Ouvre un fichier PGN (plain, .bz2, ou .zst)."""
    path = Path(path)
    suffix = "".join(path.suffixes).lower()

    if ".zst" in suffix:
        try:
            import zstandard as zstd
        except ImportError:
            raise ImportError("pip install zstandard  pour lire les .pgn.zst de Lichess")
        ctx = zstd.ZstdDecompressor()
        raw = open(path, "rb")
        return io.TextIOWrapper(ctx.stream_reader(raw), encoding="utf-8", errors="replace")

    elif ".bz2" in suffix:
        return io.TextIOWrapper(bz2.open(path, "rb"), encoding="utf-8", errors="replace")

    else:
        return open(path, encoding="utf-8", errors="replace")


def game_outcome_for_color(game: chess.pgn.Game, color: chess.Color) -> float:
    """Retourne le score du joueur de couleur `color` : 1.0 / 0.5 / 0.0."""
    result = game.headers.get("Result", "*")
    if result == "1-0":
        return 1.0 if color == chess.WHITE else 0.0
    elif result == "0-1":
        return 0.0 if color == chess.WHITE else 1.0
    elif result == "1/2-1/2":
        return 0.5
    return -1.0  # partie inachevée → exclure


def get_elo(game: chess.pgn.Game, color: chess.Color) -> Optional[int]:
    """Retourne l'ELO du joueur ou None si absent."""
    key = "WhiteElo" if color == chess.WHITE else "BlackElo"
    try:
        return int(game.headers.get(key, "0") or "0")
    except ValueError:
        return None


# ─── Iterable Dataset (streaming, pas de RAM excessive) ──────────────────────

class LichessDataset(IterableDataset):
    """
    Dataset en streaming depuis un fichier PGN Lichess.

    Génère des (X, y) tensors de forme ([68], [1]).

    X = board (64) + move (4)
    y = label in [0.0, 1.0]

    Args:
        pgn_path      : chemin vers le fichier PGN (plain, bz2, ou zst)
        min_elo       : ELO minimum du joueur qui joue le coup (défaut 1800)
        neg_per_pos   : coups négatifs par position (défaut 3)
        max_games     : nombre max de parties à lire (None = tout)
        max_ply       : ignorer les coups après N demi-coups (évite les fins techniques)
        skip_opening  : ignorer les N premiers demi-coups (ouvertures pas intéressantes)
    """

    def __init__(
        self,
        pgn_path: str | Path,
        min_elo: int = 1800,
        neg_per_pos: int = 3,
        max_games: Optional[int] = None,
        max_ply: int = 120,
        skip_opening: int = 10,
    ):
        self.pgn_path = Path(pgn_path)
        self.min_elo = min_elo
        self.neg_per_pos = neg_per_pos
        self.max_games = max_games
        self.max_ply = max_ply
        self.skip_opening = skip_opening

    def __iter__(self) -> Iterator[tuple[torch.Tensor, torch.Tensor]]:
        games_read = 0
        with open_pgn(self.pgn_path) as f:
            while True:
                if self.max_games and games_read >= self.max_games:
                    break
                game = chess.pgn.read_game(f)
                if game is None:
                    break

                # Filtrer les parties incomplètes
                result_str = game.headers.get("Result", "*")
                if result_str == "*":
                    continue

                games_read += 1
                yield from self._extract_samples(game)

    def _extract_samples(
        self, game: chess.pgn.Game
    ) -> Iterator[tuple[torch.Tensor, torch.Tensor]]:
        board = game.board()
        ply = 0

        for node in game.mainline():
            move = node.move
            color = board.turn

            # Filtres temporels
            if ply < self.skip_opening:
                board.push(move)
                ply += 1
                continue
            if ply > self.max_ply:
                break

            # Filtre ELO
            elo = get_elo(game, color)
            if elo is not None and elo < self.min_elo:
                board.push(move)
                ply += 1
                continue

            outcome = game_outcome_for_color(game, color)
            if outcome < 0:  # partie inachevée → skip
                break

            legal = list(board.legal_moves)
            if not legal or move not in legal:
                board.push(move)
                ply += 1
                continue

            # ── Échantillon positif : le coup joué ──────────────────────────
            x_pos = torch.from_numpy(encode_sample(board, move))
            # Label pondéré par l'outcome : victoire=1.0, draw=0.5, défaite=0.0
            y_pos = torch.tensor([outcome], dtype=torch.float32)
            yield x_pos, y_pos

            # ── Échantillons négatifs : coups aléatoires ─────────────────────
            others = [m for m in legal if m != move]
            neg_samples = random.sample(others, min(self.neg_per_pos, len(others)))
            for neg_move in neg_samples:
                x_neg = torch.from_numpy(encode_sample(board, neg_move))
                y_neg = torch.tensor([0.0], dtype=torch.float32)
                yield x_neg, y_neg

            board.push(move)
            ply += 1


# ─── Version en mémoire (pour petits datasets / debug) ───────────────────────

class LichessDatasetInMemory(Dataset):
    """
    Charge toutes les parties en RAM.
    Utile pour tester ou pour de petits fichiers (~10k parties max).
    """

    def __init__(self, pgn_path: str | Path, **kwargs):
        super().__init__()
        print(f"Chargement du dataset depuis {pgn_path} …")
        self.samples: list[tuple[torch.Tensor, torch.Tensor]] = []
        streaming = LichessDataset(pgn_path, **kwargs)
        for x, y in tqdm(streaming, desc="Positions extraites"):
            self.samples.append((x, y))
        print(f"  → {len(self.samples)} échantillons chargés")

    def __len__(self) -> int:
        return len(self.samples)

    def __getitem__(self, idx: int) -> tuple[torch.Tensor, torch.Tensor]:
        return self.samples[idx]


# ─── Utilitaire CLI ──────────────────────────────────────────────────────────

if __name__ == "__main__":
    import sys
    if len(sys.argv) < 2:
        print("Usage: python dataset.py <fichier.pgn[.bz2|.zst]> [max_games]")
        sys.exit(1)

    path = sys.argv[1]
    max_g = int(sys.argv[2]) if len(sys.argv) > 2 else 100

    ds = LichessDataset(path, max_games=max_g, min_elo=1800)
    count = 0
    for x, y in ds:
        count += 1
    print(f"✅ {count} échantillons extraits de {max_g} parties")
