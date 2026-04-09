/**
 * Bot Garage — Profile page
 * Manage multiple WASM bots: upload, rename, activate, delete.
 */
"use client";

import { useEffect, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import styles from "./page.module.css";

const API_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:3000";

interface BotMeta {
    name: string;
    slug: string;
    size_bytes: number;
    uploaded_at: string;
}

interface BotRegistry {
    bots: BotMeta[];
    active: string | null;
}

function formatBytes(n: number): string {
    if (n < 1024)         return `${n} B`;
    if (n < 1024 * 1024)  return `${(n / 1024).toFixed(1)} KB`;
    return `${(n / 1024 / 1024).toFixed(1)} MB`;
}

function formatDate(iso: string): string {
    try { return new Date(iso).toLocaleDateString("fr-FR", { day: "2-digit", month: "short", year: "numeric" }); }
    catch { return iso; }
}

export default function ProfilePage() {
    const router = useRouter();
    const [token, setToken]         = useState<string | null>(null);
    const [username, setUsername]   = useState<string>("");
    const [registry, setRegistry]   = useState<BotRegistry>({ bots: [], active: null });
    const [uploading, setUploading] = useState(false);
    const [botName, setBotName]     = useState("");
    const [dragOver, setDragOver]   = useState(false);
    const [message, setMessage]     = useState<{ type: "success" | "error" | "info"; text: string } | null>(null);
    const fileInputRef = useRef<HTMLInputElement>(null);

    useEffect(() => {
        const t = localStorage.getItem("ludus_token");
        const u = localStorage.getItem("ludus_username");
        if (!t) { router.push("/login"); return; }
        setToken(t);
        setUsername(u || "");
        fetchRegistry(t);
    }, []);

    const fetchRegistry = async (tok: string) => {
        try {
            const res  = await fetch(`${API_URL}/api/bots/me`, { headers: { Authorization: `Bearer ${tok}` } });
            const data = await res.json();
            setRegistry(data);
        } catch {
            setRegistry({ bots: [], active: null });
        }
    };

    const flash = (type: "success" | "error" | "info", text: string) => {
        setMessage({ type, text });
        setTimeout(() => setMessage(null), 5000);
    };

    // ── Upload ────────────────────────────────────────────────────────────────
    const handleUpload = async (file: File) => {
        if (!token) return;
        if (!file.name.endsWith(".wasm")) {
            flash("error", "Seuls les fichiers .wasm sont acceptés.");
            return;
        }
        if (file.size > 16 * 1024 * 1024) {
            flash("error", "Fichier trop grand (max 16 MB).");
            return;
        }

        const name = botName.trim() || file.name.replace(".wasm", "");
        setUploading(true);
        flash("info", "Upload en cours...");

        try {
            const buf = await file.arrayBuffer();
            const res = await fetch(`${API_URL}/api/bots/upload`, {
                method: "POST",
                headers: {
                    Authorization: `Bearer ${token}`,
                    "Content-Type": "application/octet-stream",
                    "X-Bot-Name": name,
                },
                body: buf,
            });
            const data = await res.json();
            if (res.ok) {
                flash("success", `✅ "${data.name}" ajouté au Garage ! (${formatBytes(file.size)})`);
                setBotName("");
                await fetchRegistry(token);
            } else {
                flash("error", `❌ ${data.error || "Erreur inconnue"}`);
            }
        } catch {
            flash("error", "❌ Erreur réseau.");
        } finally {
            setUploading(false);
        }
    };

    // ── Set active ────────────────────────────────────────────────────────────
    const handleSetActive = async (slug: string) => {
        if (!token) return;
        try {
            const res = await fetch(`${API_URL}/api/bots/active`, {
                method: "PUT",
                headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
                body: JSON.stringify({ slug }),
            });
            if (res.ok) {
                setRegistry(r => ({ ...r, active: slug }));
                flash("success", `✅ Bot actif mis à jour !`);
            }
        } catch {
            flash("error", "❌ Erreur réseau.");
        }
    };

    // ── Delete ────────────────────────────────────────────────────────────────
    const handleDelete = async (slug: string, name: string) => {
        if (!token) return;
        if (!confirm(`Supprimer le bot "${name}" ?`)) return;
        try {
            const res = await fetch(`${API_URL}/api/bots/${slug}`, {
                method: "DELETE",
                headers: { Authorization: `Bearer ${token}` },
            });
            const data = await res.json();
            if (res.ok) {
                setRegistry(r => ({
                    bots:   r.bots.filter(b => b.slug !== slug),
                    active: data.active ?? null,
                }));
                flash("info", `Bot "${name}" supprimé.`);
            }
        } catch {
            flash("error", "❌ Erreur réseau.");
        }
    };

    return (
        <div className={styles.page}>
            <div className={styles.container}>

                {/* ── Header ── */}
                <div className={styles.header}>
                    <div className={styles.avatar}>⚔️</div>
                    <div>
                        <h1 className={styles.username}>{username || "Joueur"}</h1>
                        <p className={styles.subtitle}>Profil Ludus</p>
                    </div>
                </div>

                {/* ── Message flash ── */}
                {message && (
                    <div className={`${styles.flash} ${styles[message.type]}`}>
                        {message.text}
                    </div>
                )}

                {/* ── Upload zone ── */}
                <div className={styles.card}>
                    <div className={styles.cardHeader}>
                        <span className={styles.cardIcon}>🚀</span>
                        <div>
                            <h2 className={styles.cardTitle}>Ajouter un Bot</h2>
                            <p className={styles.cardDesc}>Glissez un fichier .wasm ou cliquez pour parcourir.</p>
                        </div>
                    </div>

                    <input
                        id="bot-name-input"
                        className={styles.nameInput}
                        type="text"
                        placeholder="Nom du bot (optionnel)"
                        value={botName}
                        onChange={e => setBotName(e.target.value)}
                        maxLength={40}
                    />

                    <div
                        id="bot-drop-zone"
                        className={`${styles.dropZone} ${dragOver ? styles.dragOver : ""}`}
                        onDragOver={e => { e.preventDefault(); setDragOver(true); }}
                        onDragLeave={() => setDragOver(false)}
                        onDrop={e => {
                            e.preventDefault(); setDragOver(false);
                            const f = e.dataTransfer.files[0];
                            if (f) handleUpload(f);
                        }}
                        onClick={() => fileInputRef.current?.click()}
                    >
                        <div className={styles.dropIcon}>{uploading ? "⏳" : "📤"}</div>
                        <p className={styles.dropText}>
                            {uploading ? "Upload en cours..." : "Glissez votre .wasm ici ou cliquez"}
                        </p>
                        <p className={styles.dropSubtext}>Format : .wasm · Max : 16 MB · {registry.bots.length}/10 bots</p>
                        <input
                            ref={fileInputRef}
                            type="file"
                            accept=".wasm"
                            style={{ display: "none" }}
                            onChange={e => { const f = e.target.files?.[0]; if (f) handleUpload(f); }}
                        />
                    </div>
                </div>

                {/* ── Bot Garage ── */}
                <div className={styles.card}>
                    <div className={styles.cardHeader}>
                        <span className={styles.cardIcon}>🧠</span>
                        <div>
                            <h2 className={styles.cardTitle}>Bot Garage</h2>
                            <p className={styles.cardDesc}>
                                {registry.bots.length === 0
                                    ? "Aucun bot enregistré. Uploadez votre premier .wasm ci-dessus."
                                    : `${registry.bots.length} bot${registry.bots.length > 1 ? "s" : ""} — le bot actif joue automatiquement à votre place.`}
                            </p>
                        </div>
                    </div>

                    {registry.bots.length === 0 ? (
                        <div className={styles.emptyGarage}>
                            <span className={styles.emptyIcon}>🤖</span>
                            <p>Votre Garage est vide</p>
                        </div>
                    ) : (
                        <div className={styles.botGrid}>
                            {registry.bots.map(bot => {
                                const isActive = registry.active === bot.slug;
                                return (
                                    <div
                                        key={bot.slug}
                                        className={`${styles.botCard} ${isActive ? styles.botCardActive : ""}`}
                                    >
                                        {isActive && (
                                            <div className={styles.activeBadge}>⚡ Actif</div>
                                        )}
                                        <div className={styles.botIcon}>🤖</div>
                                        <h3 className={styles.botName} title={bot.name}>{bot.name}</h3>
                                        <div className={styles.botMeta}>
                                            <span>{formatBytes(bot.size_bytes)}</span>
                                            <span>{formatDate(bot.uploaded_at)}</span>
                                        </div>
                                        <div className={styles.botActions}>
                                            {!isActive && (
                                                <button
                                                    id={`activate-${bot.slug}`}
                                                    className={styles.btnActivate}
                                                    onClick={() => handleSetActive(bot.slug)}
                                                >
                                                    Activer
                                                </button>
                                            )}
                                            <button
                                                id={`delete-${bot.slug}`}
                                                className={styles.btnDelete}
                                                onClick={() => handleDelete(bot.slug, bot.name)}
                                            >
                                                🗑️
                                            </button>
                                        </div>
                                    </div>
                                );
                            })}
                        </div>
                    )}
                </div>

                {/* ── SDK Info ── */}
                <div className={styles.card}>
                    <div className={styles.cardHeader}>
                        <span className={styles.cardIcon}>📦</span>
                        <div>
                            <h2 className={styles.cardTitle}>Comment créer un bot ?</h2>
                        </div>
                    </div>
                    <ol className={styles.sdkList}>
                        <li>Installe la target WASM : <code>rustup target add wasm32-unknown-unknown</code></li>
                        <li>Implémente le trait <code>LudusBot</code> avec le Ludus SDK</li>
                        <li>Compile : <code>cargo build --release --target wasm32-unknown-unknown</code></li>
                        <li>Upload ton <code>.wasm</code> ici et donne-lui un nom !</li>
                    </ol>
                </div>
            </div>
        </div>
    );
}
