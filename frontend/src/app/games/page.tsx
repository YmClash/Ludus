import Link from "next/link";
import styles from "./page.module.css";

const games = [
    {
        id: "chess",
        name: "Échecs",
        icon: "♟️",
        description: "Le jeu des rois. 64 cases, des possibilités infinies. Stratégie, tactique, et sacrifice.",
        features: ["Castling", "En Passant", "Promotion", "Système ELO"],
        players: "2 joueurs",
        status: "online" as const,
    },
    {
        id: "checkers",
        name: "Dames",
        icon: "🔴",
        description: "Captures obligatoires, multi-sauts, couronnes. Un jeu de stratégie pure sans secrets.",
        features: ["Captures obligatoires", "Multi-saut", "Couronne", "Stratégie pure"],
        players: "2 joueurs",
        status: "online" as const,
    },
    {
        id: "ludo",
        name: "Ludo",
        icon: "🎲",
        description: "Course stratégique autour du plateau. Captures, cases sûres, et une pincée de fortune.",
        features: ["52 cases", "Cases sûres", "Captures", "Dé stratégique"],
        players: "2 joueurs",
        status: "online" as const,
    },
];

export default function GamesPage() {
    return (
        <div className={styles.page}>
            <div className="container">
                <header className={styles.header}>
                    <h1>Les Arènes</h1>
                    <p>Choisissez votre champ de bataille et prouvez votre maîtrise stratégique.</p>
                </header>

                <div className={styles.gamesGrid}>
                    {games.map((game) => (
                        <Link href={`/games/${game.id}`} key={game.id} className={styles.gameCard}>
                            <div className={styles.gameHeader}>
                                <span className={styles.gameIcon}>{game.icon}</span>
                                <div className={styles.gameStatus}>
                                    <span className={`badge ${game.status === "online" ? "badge-success" : "badge-info"}`}>
                                        {game.status === "online" ? "● En ligne" : "Bientôt"}
                                    </span>
                                </div>
                            </div>

                            <h2>{game.name}</h2>
                            <p className={styles.gameDescription}>{game.description}</p>

                            <div className={styles.features}>
                                {game.features.map((f) => (
                                    <span key={f} className={styles.feature}>
                                        {f}
                                    </span>
                                ))}
                            </div>

                            <div className={styles.gameFooter}>
                                <span className={styles.players}>👥 {game.players}</span>
                                <span className={styles.playBtn}>Jouer →</span>
                            </div>
                        </Link>
                    ))}
                </div>
            </div>
        </div>
    );
}
