"use client";

import { useState } from "react";
import { useAuth } from "@/lib/useAuth";
import styles from "./page.module.css";

export default function AuthPage() {
    const { login, signup, isAuthenticated, user, logout } = useAuth();
    const [mode, setMode] = useState<"login" | "signup">("login");
    const [username, setUsername] = useState("");
    const [password, setPassword] = useState("");
    const [confirmPassword, setConfirmPassword] = useState("");
    const [error, setError] = useState("");
    const [loading, setLoading] = useState(false);
    const [success, setSuccess] = useState("");

    const handleSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        setError("");
        setSuccess("");

        if (mode === "signup" && password !== confirmPassword) {
            setError("Les mots de passe ne correspondent pas");
            return;
        }

        setLoading(true);
        try {
            if (mode === "login") {
                await login(username, password);
                setSuccess("Connexion réussie ! Redirection...");
                setTimeout(() => (window.location.href = "/lobby"), 800);
            } else {
                await signup(username, password);
                setSuccess("Compte créé ! Redirection...");
                setTimeout(() => (window.location.href = "/lobby"), 800);
            }
        } catch (err) {
            setError(err instanceof Error ? err.message : "Une erreur est survenue");
        } finally {
            setLoading(false);
        }
    };

    if (isAuthenticated && user) {
        return (
            <div className={styles.page}>
                <div className={styles.card}>
                    <div className={styles.profileSection}>
                        <div className={styles.avatar}>⚔️</div>
                        <h2>{user.username}</h2>
                        <div className={styles.eloTag}>ELO {user.elo_rating}</div>
                    </div>
                    <div className={styles.actions}>
                        <a href="/lobby" className={styles.primaryBtn}>
                            🏟️ Rejoindre le Lobby
                        </a>
                        <button onClick={logout} className={styles.secondaryBtn}>
                            Déconnexion
                        </button>
                    </div>
                </div>
            </div>
        );
    }

    return (
        <div className={styles.page}>
            <div className={styles.card}>
                <div className={styles.header}>
                    <h1>🏛️ Ludus</h1>
                    <p className={styles.subtitle}>Le Colisée de la Logique</p>
                </div>

                {/* Toggle */}
                <div className={styles.toggle}>
                    <button
                        className={`${styles.toggleBtn} ${mode === "login" ? styles.active : ""}`}
                        onClick={() => { setMode("login"); setError(""); }}
                    >
                        Connexion
                    </button>
                    <button
                        className={`${styles.toggleBtn} ${mode === "signup" ? styles.active : ""}`}
                        onClick={() => { setMode("signup"); setError(""); }}
                    >
                        Inscription
                    </button>
                </div>

                <form onSubmit={handleSubmit} className={styles.form}>
                    <div className={styles.field}>
                        <label htmlFor="username">Nom de gladiateur</label>
                        <input
                            id="username"
                            type="text"
                            value={username}
                            onChange={(e) => setUsername(e.target.value)}
                            placeholder="CaesarMaximus"
                            minLength={3}
                            maxLength={30}
                            required
                            autoComplete="username"
                        />
                    </div>

                    <div className={styles.field}>
                        <label htmlFor="password">Mot de passe</label>
                        <input
                            id="password"
                            type="password"
                            value={password}
                            onChange={(e) => setPassword(e.target.value)}
                            placeholder="••••••••"
                            minLength={6}
                            required
                            autoComplete={mode === "login" ? "current-password" : "new-password"}
                        />
                    </div>

                    {mode === "signup" && (
                        <div className={styles.field}>
                            <label htmlFor="confirmPassword">Confirmer le mot de passe</label>
                            <input
                                id="confirmPassword"
                                type="password"
                                value={confirmPassword}
                                onChange={(e) => setConfirmPassword(e.target.value)}
                                placeholder="••••••••"
                                minLength={6}
                                required
                                autoComplete="new-password"
                            />
                        </div>
                    )}

                    {error && <div className={styles.error}>⚠️ {error}</div>}
                    {success && <div className={styles.success}>✅ {success}</div>}

                    <button
                        type="submit"
                        className={styles.submitBtn}
                        disabled={loading}
                    >
                        {loading
                            ? "⏳ Chargement..."
                            : mode === "login"
                                ? "⚔️ Entrer dans l'Arène"
                                : "🛡️ Créer mon Gladiateur"}
                    </button>
                </form>

                <p className={styles.footer}>
                    {mode === "login"
                        ? "Pas encore de compte ? "
                        : "Déjà un compte ? "}
                    <button
                        className={styles.linkBtn}
                        onClick={() => {
                            setMode(mode === "login" ? "signup" : "login");
                            setError("");
                        }}
                    >
                        {mode === "login" ? "S'inscrire" : "Se connecter"}
                    </button>
                </p>
            </div>
        </div>
    );
}
