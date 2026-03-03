/**
 * 🏛️ Ludus — WebSocket Hook (Robust Edition)
 * Real-time connection to the Rust backend with:
 *   - Exponential backoff with jitter (1s → 30s max)
 *   - Max 10 reconnect attempts before giving up
 *   - Message queue: messages sent while offline are replayed on reconnect
 *   - Auto GetState re-sync after every reconnect
 *   - Reconnect attempt counter exposed to UI
 */

"use client";

import { useCallback, useEffect, useRef, useState } from "react";

const WS_URL = process.env.NEXT_PUBLIC_WS_URL || "ws://localhost:3000";

const MAX_RECONNECT_ATTEMPTS = 10;
const BASE_DELAY_MS = 1000;   // 1s base
const MAX_DELAY_MS = 30000;  // 30s cap

// ─── WS Message Types ────────────────────────────────

/** Message from client → server */
export interface ClientMoveMessage {
    type: "MakeMove";
    player_id: string;
    from: string;
    to: string;
    promotion?: string;
}

export interface ClientResignMessage {
    type: "Resign";
    player_id: string;
}

export interface ClientGetStateMessage {
    type: "GetState";
}

export interface ClientRollDiceMessage {
    type: "RollDice";
    player_id: string;
}

export type ClientMessage =
    | ClientMoveMessage
    | ClientResignMessage
    | ClientGetStateMessage
    | ClientRollDiceMessage;

/** Message from server → client */
export interface ServerGameState {
    type: "GameState";
    turn: string;
    status: string;
    legal_moves: string[];
    move_history: string[];
    board: string[][];
}

export interface ServerMoveAccepted {
    type: "MoveAccepted";
    notation: string;
    status: string;
}

export interface ServerMoveRejected {
    type: "MoveRejected";
    reason: string;
}

export interface ServerGameOver {
    type: "GameOver";
    status: string;
}

export interface ServerError {
    type: "Error";
    message: string;
}

export interface ServerDiceRolled {
    type: "DiceRolled";
    value: number;
    legal_moves: string[];
}

export type ServerMessage =
    | ServerGameState
    | ServerMoveAccepted
    | ServerMoveRejected
    | ServerGameOver
    | ServerDiceRolled
    | ServerError;

// ─── Connection State ────────────────────────────────

export type ConnectionStatus =
    | "connecting"
    | "connected"
    | "reconnecting"   // was connected, now trying again
    | "disconnected"
    | "failed"         // gave up after MAX_RECONNECT_ATTEMPTS
    | "error";

// ─── Hook ────────────────────────────────────────────

interface UseWebSocketOptions {
    gameId: string;
    onMessage?: (msg: ServerMessage) => void;
    onConnect?: () => void;
    onDisconnect?: () => void;
    autoReconnect?: boolean;
}

export function useGameWebSocket({
    gameId,
    onMessage,
    onConnect,
    onDisconnect,
    autoReconnect = true,
}: UseWebSocketOptions) {
    const wsRef = useRef<WebSocket | null>(null);
    const reconnectTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null);
    const attemptRef = useRef(0);          // current reconnect attempt count
    const wasConnectedRef = useRef(false);      // distinguish first connect from reconnect
    const messageQueueRef = useRef<ClientMessage[]>([]); // queued while offline

    const [status, setStatus] = useState<ConnectionStatus>("disconnected");
    const [lastMessage, setLastMessage] = useState<ServerMessage | null>(null);
    const [reconnectAttempt, setReconnectAttempt] = useState(0);

    // Keep callback refs stable so `connect` doesn't re-create on every render
    const onMessageRef = useRef(onMessage);
    const onConnectRef = useRef(onConnect);
    const onDisconnectRef = useRef(onDisconnect);
    useEffect(() => { onMessageRef.current = onMessage; }, [onMessage]);
    useEffect(() => { onConnectRef.current = onConnect; }, [onConnect]);
    useEffect(() => { onDisconnectRef.current = onDisconnect; }, [onDisconnect]);

    // ── Compute next backoff delay (exponential + ±20% jitter) ─────────────
    const getDelay = (attempt: number): number => {
        const exp = Math.min(BASE_DELAY_MS * Math.pow(2, attempt), MAX_DELAY_MS);
        const jitter = exp * 0.2 * (Math.random() * 2 - 1); // ±20%
        return Math.round(exp + jitter);
    };

    // ── Flush the message queue after reconnecting ──────────────────────────
    const flushQueue = useCallback(() => {
        const ws = wsRef.current;
        if (!ws || ws.readyState !== WebSocket.OPEN) return;
        const queued = messageQueueRef.current.splice(0);
        for (const msg of queued) {
            console.log("[WS] Replaying queued message:", msg.type);
            ws.send(JSON.stringify(msg));
        }
    }, []);

    // ── Core connect function ───────────────────────────────────────────────
    const connect = useCallback(() => {
        // Already connected or connecting — skip
        if (
            wsRef.current?.readyState === WebSocket.OPEN ||
            wsRef.current?.readyState === WebSocket.CONNECTING
        ) return;

        // Gave up already
        if (attemptRef.current >= MAX_RECONNECT_ATTEMPTS) {
            setStatus("failed");
            return;
        }

        // Close stale socket
        if (wsRef.current) {
            wsRef.current.onclose = null; // prevent double-scheduling
            wsRef.current.close();
            wsRef.current = null;
        }

        const isReconnect = wasConnectedRef.current;
        setStatus(isReconnect ? "reconnecting" : "connecting");
        setReconnectAttempt(attemptRef.current);

        const url = `${WS_URL}/ws/game/${gameId}`;
        console.log(`[WS] ${isReconnect ? "Re" : ""}connecting (attempt ${attemptRef.current + 1}/${MAX_RECONNECT_ATTEMPTS}):`, url);

        const ws = new WebSocket(url);
        wsRef.current = ws;

        ws.onopen = () => {
            console.log("[WS] Connected!");
            attemptRef.current = 0;       // reset backoff
            wasConnectedRef.current = true;
            setStatus("connected");
            setReconnectAttempt(0);
            onConnectRef.current?.();

            // Re-sync state after every (re)connect
            ws.send(JSON.stringify({ type: "GetState" } satisfies ClientMessage));

            // Replay any queued messages
            flushQueue();
        };

        ws.onmessage = (event) => {
            try {
                const msg: ServerMessage = JSON.parse(event.data);
                console.log("[WS] Received:", msg.type, msg);
                setLastMessage(msg);
                onMessageRef.current?.(msg);
            } catch (e) {
                console.error("[WS] Failed to parse message:", e, event.data);
            }
        };

        ws.onclose = (event) => {
            console.log("[WS] Disconnected, code:", event.code, "reason:", event.reason);
            wsRef.current = null;
            onDisconnectRef.current?.();

            // Normal close (1000) or gave up — don't retry
            if (!autoReconnect || event.code === 1000) {
                setStatus("disconnected");
                return;
            }

            attemptRef.current += 1;
            if (attemptRef.current >= MAX_RECONNECT_ATTEMPTS) {
                console.warn("[WS] Max reconnect attempts reached. Giving up.");
                setStatus("failed");
                return;
            }

            const delay = getDelay(attemptRef.current);
            console.log(`[WS] Will reconnect in ${delay}ms (attempt ${attemptRef.current}/${MAX_RECONNECT_ATTEMPTS})...`);
            setStatus("reconnecting");
            setReconnectAttempt(attemptRef.current);
            reconnectTimeoutRef.current = setTimeout(connect, delay);
        };

        ws.onerror = (event) => {
            console.error("[WS] Error:", event);
            setStatus("error");
            // onclose will fire after onerror, which will schedule reconnect
        };
    }, [gameId, autoReconnect, flushQueue]); // stable — no callback deps

    // ── Disconnect (user-initiated, code 1000 = no retry) ──────────────────
    const disconnect = useCallback(() => {
        if (reconnectTimeoutRef.current) {
            clearTimeout(reconnectTimeoutRef.current);
            reconnectTimeoutRef.current = null;
        }
        attemptRef.current = 0;
        wasConnectedRef.current = false;
        messageQueueRef.current = [];
        if (wsRef.current) {
            wsRef.current.onclose = null;
            wsRef.current.close(1000, "User disconnect");
            wsRef.current = null;
        }
        setStatus("disconnected");
        setReconnectAttempt(0);
    }, []);

    // ── Send a message (queue if disconnected) ──────────────────────────────
    const sendMessage = useCallback((msg: ClientMessage) => {
        if (wsRef.current?.readyState === WebSocket.OPEN) {
            const json = JSON.stringify(msg);
            console.log("[WS] Sending:", msg.type, json);
            wsRef.current.send(json);
        } else {
            // Queue non-GetState messages to replay on reconnect
            if (msg.type !== "GetState") {
                console.warn("[WS] Not connected — queuing:", msg.type);
                messageQueueRef.current.push(msg);
            }
        }
    }, []);

    // ── Convenience senders ─────────────────────────────────────────────────
    const sendMove = useCallback(
        (playerId: string, from: string, to: string, promotion?: string) => {
            sendMessage({ type: "MakeMove", player_id: playerId, from, to, promotion });
        },
        [sendMessage]
    );

    const sendResign = useCallback(
        (playerId: string) => {
            sendMessage({ type: "Resign", player_id: playerId });
        },
        [sendMessage]
    );

    const requestState = useCallback(() => {
        sendMessage({ type: "GetState" });
    }, [sendMessage]);

    const sendRollDice = useCallback(
        (playerId: string) => {
            sendMessage({ type: "RollDice", player_id: playerId });
        },
        [sendMessage]
    );

    // ── Cleanup on unmount ──────────────────────────────────────────────────
    useEffect(() => {
        return () => {
            if (reconnectTimeoutRef.current) clearTimeout(reconnectTimeoutRef.current);
            if (wsRef.current) {
                wsRef.current.onclose = null;
                wsRef.current.close(1000, "Unmount");
            }
        };
    }, []);

    return {
        status,
        lastMessage,
        reconnectAttempt,      // 0 = connected, >0 = retrying
        maxReconnectAttempts: MAX_RECONNECT_ATTEMPTS,
        connect,
        disconnect,
        sendMessage,
        sendMove,
        sendResign,
        requestState,
        sendRollDice,
    };
}
