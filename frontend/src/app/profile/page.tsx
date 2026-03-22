/**
 * Profile page — Bot Wallet UI
 * Allows users to upload/remove their Ludus bot WASM file.
 */
"use client";

import { useEffect, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import styles from "./page.module.css";

const API_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:3000";

interface BotStatus {
    registered: boolean;
    path?: string;
}

export default function ProfilePage() {
    const router = useRouter();
    const [token, setToken] = useState<string | null>(null);
    const [username, setUsername] = useState<string>("");
    const [botStatus, setBotStatus] = useState<BotStatus | null>(null);
    const [uploading, setUploading] = useState(false);
    const [message, setMessage] = useState<{ type: "success" | "error" | "info"; text: string } | null>(null);
    const [dragOver, setDragOver] = useState(false);
    const fileInputRef = useRef<HTMLInputElement>(null);

    // ── Load auth token and bot status ──────────────────────────────────────
    useEffect(() => {
        const t = localStorage.getItem("ludus_token");
        const u = localStorage.getItem("ludus_username");
        if (!t) {
            router.push("/login");
            return;
        }
        setToken(t);
        setUsername(u || "");
        fetchBotStatus(t);
    }, []);

    const fetchBotStatus = async (authToken: string) => {
        try {
            const res = await fetch(`${API_URL}/api/bots/me`, {
                headers: { Authorization: `Bearer ${authToken}` },
            });
            const data = await res.json();
            setBotStatus(data);
        } catch {
            setBotStatus({ registered: false });
        }
    };

    // ── Upload handler ──────────────────────────────────────────────────────
    const handleUpload = async (file: File) => {
        if (!token) return;
        if (!file.name.endsWith(".wasm")) {
            setMessage({ type: "error", text: "❌ Seuls les fichiers .wasm sont acceptés." });
            return;
        }
        if (file.size > 16 * 1024 * 1024) {
            setMessage({ type: "error", text: "❌ Fichier trop grand (max 16 MB)." });
            return;
        }

        setUploading(true);
        setMessage({ type: "info", text: "⏳ Upload en cours..." });

        try {
            const arrayBuffer = await file.arrayBuffer();
            const res = await fetch(`${API_URL}/api/bots/upload`, {
                method: "POST",
                headers: {
                    Authorization: `Bearer ${token}`,
                    "Content-Type": "application/octet-stream",
                },
                body: arrayBuffer,
            });

            const data = await res.json();
            if (res.ok) {
                setMessage({ type: "success", text: `✅ Bot enregistré avec succès ! (${(file.size / 1024).toFixed(1)} KB)` });
                setBotStatus({ registered: true, path: file.name });
            } else {
                setMessage({ type: "error", text: `❌ ${data.error || "Erreur inconnue"}` });
            }
        } catch (e) {
            setMessage({ type: "error", text: "❌ Erreur réseau" });
        } finally {
            setUploading(false);
        }
    };

    // ── Delete handler ──────────────────────────────────────────────────────
    const handleDelete = async () => {
        if (!token) return;
        setMessage(null);
        try {
            await fetch(`${API_URL}/api/bots/me`, {
                method: "DELETE",
                headers: { Authorization: `Bearer ${token}` },
            });
            setBotStatus({ registered: false });
            setMessage({ type: "info", text: "🗑️ Bot supprimé." });
        } catch {
            setMessage({ type: "error", text: "❌ Erreur lors de la suppression." });
        }
    };

    // ── Drag & drop ─────────────────────────────────────────────────────────
    const handleDrop = (e: React.DragEvent) => {
        e.preventDefault();
        setDragOver(false);
        const file = e.dataTransfer.files[0];
        if (file) handleUpload(file);
    };

    return (
        <div className={styles.page}>
            <div className={styles.container}>
                {/* Header */}
                <div className={styles.header}>
                    <div className={styles.avatar}>⚔️</div>
                    <div>
                        <h1 className={styles.username}>{username || "Joueur"}</h1>
                        <p className={styles.subtitle}>Profil Ludus</p>
                    </div>
                </div>

                {/* Bot Wallet Card */}
                <div className={styles.card}>
                    <div className={styles.cardHeader}>
                        <span className={styles.cardIcon}>🧠</span>
                        <div>
                            <h2 className={styles.cardTitle}>Mon Bot</h2>
                            <p className={styles.cardDesc}>
                                Uploadez un fichier <code>.wasm</code> compilé avec le Ludus SDK.
                                Le serveur jouera automatiquement à votre place.
                            </p>
                        </div>
                    </div>

                    {/* Status Indicator */}
                    {botStatus && (
                        <div className={`${styles.statusBadge} ${botStatus.registered ? styles.active : styles.inactive}`}>
                            {botStatus.registered ? "🟢 Bot actif" : "🔴 Aucun bot enregistré"}
                        </div>
                    )}

                    {/* Drop Zone */}
                    <div
                        className={`${styles.dropZone} ${dragOver ? styles.dragOver : ""}`}
                        onDragOver={(e) => { e.preventDefault(); setDragOver(true); }}
                        onDragLeave={() => setDragOver(false)}
                        onDrop={handleDrop}
                        onClick={() => fileInputRef.current?.click()}
                    >
                        <div className={styles.dropIcon}>{uploading ? "⏳" : "📤"}</div>
                        <p className={styles.dropText}>
                            {uploading
                                ? "Upload en cours..."
                                : "Glissez votre .wasm ici ou cliquez pour parcourir"}
                        </p>
                        <p className={styles.dropSubtext}>Format: .wasm · Max: 16 MB</p>
                        <input
                            ref={fileInputRef}
                            type="file"
                            accept=".wasm"
                            style={{ display: "none" }}
                            onChange={(e) => {
                                const file = e.target.files?.[0];
                                if (file) handleUpload(file);
                            }}
                        />
                    </div>

                    {/* Message */}
                    {message && (
                        <div className={`${styles.message} ${styles[message.type]}`}>
                            {message.text}
                        </div>
                    )}

                    {/* Actions */}
                    {botStatus?.registered && (
                        <button className={styles.deleteBtn} onClick={handleDelete}>
                            🗑️ Supprimer mon bot
                        </button>
                    )}

                    {/* SDK link */}
                    <div className={styles.sdkInfo}>
                        <h3>📦 Comment créer un bot ?</h3>
                        <ol>
                            <li>Installe la target WASM : <code>rustup target add wasm32-unknown-unknown</code></li>
                            <li>Implémente le trait <code>LudusBot</code> avec le Ludus SDK</li>
                            <li>Compile : <code>cargo build --release --target wasm32-unknown-unknown</code></li>
                            <li>Upload le <code>.wasm</code> ici</li>
                        </ol>
                        <p>Voir le SDK dans <code>ludus-sdk/README.md</code> pour un exemple complet.</p>
                    </div>
                </div>
            </div>
        </div>
    );
}
