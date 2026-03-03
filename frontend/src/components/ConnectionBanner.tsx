/**
 * ConnectionBanner — shows reconnection status during WebSocket disruptions.
 * Hidden when connected. Shows a colored bar with retry count otherwise.
 */
"use client";

import { type ConnectionStatus } from "@/lib/useWebSocket";

interface Props {
    status: ConnectionStatus;
    reconnectAttempt: number;
    maxAttempts: number;
    onManualRetry?: () => void;
}

const bannerStyle: Record<string, React.CSSProperties> = {
    base: {
        position: "fixed",
        top: "64px",          // below navbar
        left: 0,
        right: 0,
        zIndex: 1000,
        padding: "8px 16px",
        textAlign: "center",
        fontSize: "0.85rem",
        fontWeight: 600,
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        gap: "12px",
        transition: "all 0.3s ease",
        backdropFilter: "blur(8px)",
    },
    reconnecting: {
        background: "rgba(234, 179, 8, 0.15)",
        borderBottom: "1px solid rgba(234, 179, 8, 0.4)",
        color: "#fde68a",
    },
    failed: {
        background: "rgba(239, 68, 68, 0.15)",
        borderBottom: "1px solid rgba(239, 68, 68, 0.4)",
        color: "#fca5a5",
    },
    error: {
        background: "rgba(239, 68, 68, 0.1)",
        borderBottom: "1px solid rgba(239, 68, 68, 0.3)",
        color: "#fca5a5",
    },
    connecting: {
        background: "rgba(59, 130, 246, 0.1)",
        borderBottom: "1px solid rgba(59, 130, 246, 0.3)",
        color: "#93c5fd",
    },
};

const btnStyle: React.CSSProperties = {
    background: "rgba(255,255,255,0.1)",
    border: "1px solid rgba(255,255,255,0.25)",
    borderRadius: "6px",
    color: "inherit",
    padding: "3px 10px",
    cursor: "pointer",
    fontSize: "0.8rem",
};

export default function ConnectionBanner({
    status,
    reconnectAttempt,
    maxAttempts,
    onManualRetry,
}: Props) {
    if (status === "connected" || status === "disconnected") return null;

    let style = { ...bannerStyle.base };
    let message = "";
    let showBtn = false;

    if (status === "reconnecting") {
        style = { ...style, ...bannerStyle.reconnecting };
        message = `⚡ Reconnexion en cours... (${reconnectAttempt}/${maxAttempts})`;
    } else if (status === "connecting") {
        style = { ...style, ...bannerStyle.connecting };
        message = "⏳ Connexion en cours...";
    } else if (status === "failed") {
        style = { ...style, ...bannerStyle.failed };
        message = "❌ Connexion impossible après plusieurs tentatives.";
        showBtn = true;
    } else if (status === "error") {
        style = { ...style, ...bannerStyle.error };
        message = "⚠️ Erreur de connexion, nouvelle tentative...";
    }

    return (
        <div style={style} role="alert" aria-live="polite">
            <span>{message}</span>
            {showBtn && onManualRetry && (
                <button style={btnStyle} onClick={onManualRetry}>
                    Réessayer
                </button>
            )}
            {showBtn && (
                <button style={btnStyle} onClick={() => window.location.reload()}>
                    Rafraîchir la page
                </button>
            )}
        </div>
    );
}
