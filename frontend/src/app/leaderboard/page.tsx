"use client";

import { useEffect, useState } from "react";
import { getLeaderboard, ProfileResponse } from "@/lib/api";
import styles from "./page.module.css";

export default function LeaderboardPage() {
    const [players, setPlayers] = useState<ProfileResponse[]>([]);
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState("");

    useEffect(() => {
        (async () => {
            try {
                const data = await getLeaderboard();
                setPlayers(data);
            } catch (e) {
                setError(e instanceof Error ? e.message : "Erreur de chargement");
            } finally {
                setLoading(false);
            }
        })();
    }, []);

    const getMedal = (rank: number) => {
        if (rank === 0) return "🥇";
        if (rank === 1) return "🥈";
        if (rank === 2) return "🥉";
        return `${rank + 1}`;
    };

    const getTier = (elo: number) => {
        if (elo >= 2000) return { label: "Légende", cls: styles.tierLegend };
        if (elo >= 1600) return { label: "Maître", cls: styles.tierMaster };
        if (elo >= 1400) return { label: "Vétéran", cls: styles.tierVeteran };
        if (elo >= 1200) return { label: "Gladiateur", cls: styles.tierGlad };
        return { label: "Novice", cls: styles.tierNovice };
    };

    return (
        <div className={styles.page}>
            <div className={styles.container}>
                <div className={styles.header}>
                    <h1>🏆 Classement</h1>
                    <p className={styles.subtitle}>
                        Les gladiateurs les plus redoutables de l&apos;arène
                    </p>
                </div>

                {loading && <div className={styles.loading}>⏳ Chargement...</div>}
                {error && <div className={styles.error}>⚠️ {error}</div>}

                {!loading && !error && players.length === 0 && (
                    <div className={styles.empty}>
                        <p>🏟️ L&apos;arène est vide. Soyez le premier gladiateur !</p>
                        <a href="/auth" className={styles.ctaBtn}>
                            Créer un compte
                        </a>
                    </div>
                )}

                {!loading && players.length > 0 && (
                    <div className={styles.table}>
                        <div className={styles.tableHeader}>
                            <span className={styles.colRank}>#</span>
                            <span className={styles.colName}>Gladiateur</span>
                            <span className={styles.colElo}>ELO</span>
                            <span className={styles.colTier}>Titre</span>
                            <span className={styles.colGames}>Parties</span>
                            <span className={styles.colWinRate}>Win %</span>
                        </div>
                        {players.map((p, i) => {
                            const tier = getTier(p.elo_rating);
                            return (
                                <div
                                    key={p.id}
                                    className={`${styles.row} ${i < 3 ? styles.topRow : ""}`}
                                >
                                    <span className={`${styles.colRank} ${i < 3 ? styles.medalRank : ""}`}>
                                        {getMedal(i)}
                                    </span>
                                    <span className={styles.colName}>
                                        <strong>{p.username}</strong>
                                    </span>
                                    <span className={styles.colElo}>
                                        <span className={styles.eloValue}>{p.elo_rating}</span>
                                    </span>
                                    <span className={`${styles.colTier} ${tier.cls}`}>
                                        {tier.label}
                                    </span>
                                    <span className={styles.colGames}>
                                        {p.games_played}
                                        <span className={styles.record}>
                                            ({p.games_won}W/{p.games_lost}L/{p.games_drawn}D)
                                        </span>
                                    </span>
                                    <span className={styles.colWinRate}>
                                        {p.win_rate.toFixed(1)}%
                                    </span>
                                </div>
                            );
                        })}
                    </div>
                )}
            </div>
        </div>
    );
}
