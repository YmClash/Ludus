"use client";

import { useEffect, useState, useCallback } from "react";
import styles from "./page.module.css";
import { createGame, listGames, joinGame, getUserInfo, type GameMetadata, type CreateGameRequest } from "@/lib/api";
import { usePlayerId } from "@/lib/usePlayerId";

export default function LobbyPage() {
    const playerId = usePlayerId();
    const [games, setGames] = useState<GameMetadata[]>([]);
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState<string | null>(null);
    const [showCreate, setShowCreate] = useState(false);
    const [creating, setCreating] = useState(false);
    const [playerNames, setPlayerNames] = useState<Record<string, string>>({});

    // Create game form state
    const [gameType, setGameType] = useState<"Chess" | "Checkers" | "Ludo">("Chess");
    const [duelMode, setDuelMode] = useState<"HumanVsHuman" | "BotVsBot" | "HumanVsBot">("HumanVsHuman");
    const [stakeAmount, setStakeAmount] = useState(50);

    const fetchGames = useCallback(async () => {
        try {
            setLoading(true);
            setError(null);
            const data = await listGames();
            setGames(data);
        } catch (e) {
            setError(e instanceof Error ? e.message : "Impossible de charger les jeux");
        } finally {
            setLoading(false);
        }
    }, []);

    useEffect(() => {
        fetchGames();
        const interval = setInterval(fetchGames, 10000); // Refresh every 10s
        return () => clearInterval(interval);
    }, [fetchGames]);

    // Resolve player UUIDs to usernames
    useEffect(() => {
        const ids = new Set<string>();
        for (const g of games) {
            if (g.player_white && !playerNames[g.player_white]) ids.add(g.player_white);
            if (g.player_black && !playerNames[g.player_black]) ids.add(g.player_black);
        }
        if (ids.size === 0) return;
        (async () => {
            const newNames: Record<string, string> = {};
            for (const id of ids) {
                try {
                    const info = await getUserInfo(id);
                    newNames[id] = info.username;
                } catch {
                    newNames[id] = id.slice(0, 8) + "...";
                }
            }
            setPlayerNames(prev => ({ ...prev, ...newNames }));
        })();
    }, [games]); // eslint-disable-line react-hooks/exhaustive-deps

    const handleCreate = async () => {
        if (!playerId) return;
        setCreating(true);
        try {
            const req: CreateGameRequest = {
                game_type: gameType,
                duel_mode: duelMode,
                player_id: playerId,
                stake_amount: stakeAmount,
            };
            const res = await createGame(req);
            setShowCreate(false);
            await fetchGames();
            // Navigate to game
            const gameSlug = gameType.toLowerCase();
            window.location.href = `/games/${gameSlug}?id=${res.game_id}`;
        } catch (e) {
            setError(e instanceof Error ? e.message : "Erreur lors de la création");
        } finally {
            setCreating(false);
        }
    };

    const handleJoin = async (gameId: string, gameType: string) => {
        if (!playerId) return;
        try {
            await joinGame(gameId, { player_id: playerId });
            const slug = gameType.toLowerCase();
            window.location.href = `/games/${slug}?id=${gameId}`;
        } catch (e) {
            setError(e instanceof Error ? e.message : "Erreur lors de la connexion");
        }
    };

    const gameIcon = (type: string) => {
        switch (type) {
            case "Chess": return "♟️";
            case "Checkers": return "🔴";
            case "Ludo": return "🎲";
            default: return "🎮";
        }
    };

    const statusBadge = (status: string) => {
        switch (status) {
            case "WaitingForPlayers":
                return <span className="badge badge-gold">⏳ En attente</span>;
            case "InProgress":
            case "Check":
                return <span className="badge badge-success">⚔️ En cours</span>;
            case "Checkmate":
            case "Stalemate":
            case "Draw":
            case "Resigned":
                return <span className="badge badge-info">✅ Terminé</span>;
            default:
                return <span className="badge badge-info">{status}</span>;
        }
    };

    return (
        <div className={styles.page}>
            <div className="container">
                <header className={styles.header}>
                    <h1>🏟️ Le Lobby</h1>
                    <p>Trouvez un adversaire ou créez votre propre duel.</p>
                    {playerId && (
                        <p style={{ fontSize: "0.75rem", color: "var(--text-muted)", marginTop: "0.5rem" }}>
                            Votre ID: {playerId.slice(0, 8)}...
                        </p>
                    )}
                </header>

                <div className={styles.actions}>
                    <button className="btn btn-primary" onClick={() => setShowCreate(!showCreate)}>
                        ⚔️ {showCreate ? "Annuler" : "Créer un Duel"}
                    </button>
                    <button className="btn btn-secondary" onClick={fetchGames} disabled={loading}>
                        🔄 {loading ? "Chargement..." : "Rafraîchir"}
                    </button>
                </div>

                {/* Create Game Form */}
                {showCreate && (
                    <div className={styles.createForm}>
                        <h3>Créer un nouveau duel</h3>
                        <div className={styles.formGrid}>
                            <div className={styles.formGroup}>
                                <label>Jeu</label>
                                <select value={gameType} onChange={(e) => setGameType(e.target.value as typeof gameType)}>
                                    <option value="Chess">♟️ Échecs</option>
                                    <option value="Checkers">🔴 Dames</option>
                                    <option value="Ludo">🎲 Ludo</option>
                                </select>
                            </div>
                            <div className={styles.formGroup}>
                                <label>Mode</label>
                                <select value={duelMode} onChange={(e) => setDuelMode(e.target.value as typeof duelMode)}>
                                    <option value="HumanVsHuman">👤 vs 👤</option>
                                    <option value="HumanVsBot">👤 vs 🤖</option>
                                    <option value="BotVsBot">🤖 vs 🤖</option>
                                </select>
                            </div>
                            <div className={styles.formGroup}>
                                <label>Mise (🪙)</label>
                                <input
                                    type="number"
                                    value={stakeAmount}
                                    onChange={(e) => setStakeAmount(Number(e.target.value))}
                                    min={1}
                                />
                            </div>
                        </div>
                        <button
                            className="btn btn-primary"
                            onClick={handleCreate}
                            disabled={creating || !playerId}
                            style={{ marginTop: "1rem" }}
                        >
                            {creating ? "Création..." : "⚔️ Lancer le Duel"}
                        </button>
                    </div>
                )}

                {/* Error display */}
                {error && (
                    <div className={styles.errorBar}>
                        ⚠️ {error}
                        <button onClick={() => setError(null)} className={styles.dismissBtn}>✕</button>
                    </div>
                )}

                {/* Games Table */}
                <div className={styles.table}>
                    <div className={styles.tableHeader}>
                        <span>Jeu</span>
                        <span>Mode</span>
                        <span>Joueurs</span>
                        <span>Mise</span>
                        <span>Statut</span>
                        <span>Action</span>
                    </div>

                    {loading && games.length === 0 ? (
                        <div className={styles.emptyState}>
                            <p>⏳ Chargement des duels...</p>
                        </div>
                    ) : games.length === 0 ? (
                        <div className={styles.emptyState}>
                            <p>🏛️ Pas de duels en cours. Soyez le premier à créer un duel !</p>
                        </div>
                    ) : (
                        games.map((game) => (
                            <div key={game.id} className={styles.tableRow}>
                                <span className={styles.gameName}>
                                    {gameIcon(game.game_type)} {game.game_type}
                                </span>
                                <span className={styles.mode}>{game.duel_mode}</span>
                                <span>
                                    {playerNames[game.player_white] || game.player_white.slice(0, 8) + "..."}
                                    {game.player_black
                                        ? ` vs ${playerNames[game.player_black] || game.player_black.slice(0, 8) + "..."}`
                                        : " vs ???"}
                                </span>
                                <span className={styles.stake}>{game.stake.amount} 🪙</span>
                                <span>{statusBadge(game.status)}</span>
                                <span>
                                    {game.status === "WaitingForPlayers" && game.player_white !== playerId ? (
                                        <button
                                            className="btn btn-primary"
                                            style={{ padding: "0.5rem 1.2rem", fontSize: "0.85rem", fontWeight: 700 }}
                                            onClick={() => handleJoin(game.id, game.game_type)}
                                        >
                                            ⚔️ Rejoindre le Défi
                                        </button>
                                    ) : game.status === "WaitingForPlayers" && game.player_white === playerId ? (
                                        <button
                                            className="btn btn-secondary"
                                            style={{ padding: "0.4rem 1rem", fontSize: "0.8rem" }}
                                            onClick={() => {
                                                const slug = game.game_type.toLowerCase();
                                                window.location.href = `/games/${slug}?id=${game.id}`;
                                            }}
                                        >
                                            ⏳ En attente...
                                        </button>
                                    ) : (game.status === "InProgress" || game.status === "Check") ? (
                                        <button
                                            className="btn btn-secondary"
                                            style={{ padding: "0.4rem 1rem", fontSize: "0.8rem" }}
                                            onClick={() => {
                                                const slug = game.game_type.toLowerCase();
                                                window.location.href = `/games/${slug}?id=${game.id}`;
                                            }}
                                        >
                                            {game.player_white === playerId || game.player_black === playerId
                                                ? "▶️ Reprendre"
                                                : "👁️ Regarder"}
                                        </button>
                                    ) : (
                                        <button
                                            className="btn btn-secondary"
                                            style={{ padding: "0.4rem 1rem", fontSize: "0.8rem" }}
                                            onClick={() => {
                                                const slug = game.game_type.toLowerCase();
                                                window.location.href = `/games/${slug}?id=${game.id}`;
                                            }}
                                        >
                                            📋 Revoir
                                        </button>
                                    )}
                                </span>
                            </div>
                        ))
                    )}
                </div>
            </div>
        </div>
    );
}
