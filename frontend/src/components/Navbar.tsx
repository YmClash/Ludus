"use client";

import Link from "next/link";
import { useState, useEffect } from "react";
import styles from "./Navbar.module.css";

interface AuthUser {
    player_id: string;
    username: string;
    elo_rating: number;
}

export function Navbar() {
    const [isMenuOpen, setIsMenuOpen] = useState(false);
    const [user, setUser] = useState<AuthUser | null>(null);

    useEffect(() => {
        try {
            const saved = localStorage.getItem("ludus_user");
            if (saved) setUser(JSON.parse(saved));
        } catch { /* empty */ }
    }, []);

    const handleLogout = () => {
        localStorage.removeItem("ludus_token");
        localStorage.removeItem("ludus_user");
        setUser(null);
        window.location.href = "/";
    };

    return (
        <nav className={`${styles.navbar} glass`}>
            <div className={styles.container}>
                <Link href="/" className={styles.logo}>
                    <span className={styles.logoIcon}>🏛️</span>
                    <span className={styles.logoText}>LUDUS</span>
                </Link>

                <div className={`${styles.links} ${isMenuOpen ? styles.open : ""}`}>
                    <Link href="/games" className={styles.link}>
                        ⚔️ Jeux
                    </Link>
                    <Link href="/lobby" className={styles.link}>
                        🏟️ Lobby
                    </Link>
                    <Link href="/leaderboard" className={styles.link}>
                        🏆 Classement
                    </Link>
                    {user && (
                        <Link href="/profile" className={styles.link}>
                            🤖 Mon Bot
                        </Link>
                    )}
                </div>

                <div className={styles.actions}>
                    {user ? (
                        <>
                            <Link href="/auth" className={styles.userBadge}>
                                <span className={styles.userName}>{user.username}</span>
                                <span className={styles.userElo}>ELO {user.elo_rating}</span>
                            </Link>
                            <button
                                onClick={handleLogout}
                                className="btn btn-secondary"
                                style={{ padding: "0.5rem 1rem", fontSize: "0.85rem" }}
                            >
                                Déconnexion
                            </button>
                        </>
                    ) : (
                        <>
                            <Link
                                href="/auth"
                                className="btn btn-secondary"
                                style={{ padding: "0.5rem 1rem", fontSize: "0.85rem" }}
                            >
                                Connexion
                            </Link>
                            <Link
                                href="/auth"
                                className="btn btn-primary"
                                style={{ padding: "0.5rem 1rem", fontSize: "0.85rem" }}
                            >
                                S&apos;inscrire
                            </Link>
                        </>
                    )}
                </div>

                <button
                    className={styles.menuToggle}
                    onClick={() => setIsMenuOpen(!isMenuOpen)}
                    aria-label="Toggle menu"
                >
                    <span className={styles.menuBar}></span>
                    <span className={styles.menuBar}></span>
                    <span className={styles.menuBar}></span>
                </button>
            </div>
        </nav>
    );
}
