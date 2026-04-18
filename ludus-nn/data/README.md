# Données d'entraînement — Lichess Database

## Télécharger les parties

Lichess publie ses parties mensuelles sur : https://database.lichess.org/

```bash
# Exemple : Janvier 2024 (format .zst recommandé — plus rapide)
cd ludus-nn/data

# Partie Standard (la plus grande base)
curl -O https://database.lichess.org/standard/lichess_db_standard_rated_2024-01.pgn.zst

# Size indicative : 3-15 GB compressé selon le mois
```

## Fichier recommandé pour débuter

Pour un premier entraînement rapide, utilise un fichier plus petit :

```bash
# Parties de Janvier 2013 (~100MB, parfait pour tester)
curl -O https://database.lichess.org/standard/lichess_db_standard_rated_2013-01.pgn.zst
```

## Utiliser les données

```bash
cd ludus-nn

# Test rapide (100 parties)
python src/dataset.py data/lichess_db_standard_rated_2013-01.pgn.zst 100

# Entraîner sur 10 000 parties (ELO > 1800)
python src/train.py \
    --pgn data/lichess_db_standard_rated_2024-01.pgn.zst \
    --max-games 10000 \
    --min-elo 1800 \
    --epochs 5

# Entrainer un reseau NNUE avec 50 epoch
python src/train_nnue.py `
    --pgn data\lichess_db_standard_rated_2013-01.pgn.zst `
    --H 64 `
    --max-games 5000 `
    --min-elo 1800 `
    --epochs 50 `
    --batch-size 512 `
```


## Filtres recommandés

| Paramètre | Valeur | Raison |
|---|---|---|
| `--min-elo` | 1800 | Parties de qualité |
| `--max-games` | 50 000 | Bon compromis vitesse/qualité |
| `--skip-opening` | 10 | Évite les théories d'ouverture figées |
| `--max-ply` | 120 | Évite les fins techniques répétitives |
| `--neg-per-pos` | 3 | 3 coups aléatoires par position |

## Format des données

Chaque fichier Lichess est du PGN compressé en `.zst` (zstandard).
Le pipeline `dataset.py` les lit en streaming — pas besoin de décompresser.
