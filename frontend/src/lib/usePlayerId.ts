/**
 * 🏛️ Ludus — usePlayerId hook
 * Returns the authenticated user's player_id when logged in,
 * otherwise generates and persists a guest UUID in localStorage.
 */

"use client";

import { useEffect, useState } from "react";

function generateUUID(): string {
    return "xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx".replace(/[xy]/g, (c) => {
        const r = (Math.random() * 16) | 0;
        const v = c === "x" ? r : (r & 0x3) | 0x8;
        return v.toString(16);
    });
}

export function usePlayerId(): string {
    const [playerId, setPlayerId] = useState<string>("");

    useEffect(() => {
        // Prefer authenticated user's ID
        try {
            const userJson = localStorage.getItem("ludus_user");
            if (userJson) {
                const user = JSON.parse(userJson);
                if (user.player_id) {
                    setPlayerId(user.player_id);
                    return;
                }
            }
        } catch { /* ignore */ }

        // Fallback: guest UUID
        let id = localStorage.getItem("ludus_player_id");
        if (!id) {
            id = generateUUID();
            localStorage.setItem("ludus_player_id", id);
        }
        setPlayerId(id);
    }, []);

    return playerId;
}
