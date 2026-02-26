/**
 * 🏛️ Ludus — WebSocket Hook
 * Real-time connection to the Rust backend for live game updates.
 */

"use client";

import { useCallback, useEffect, useRef, useState } from "react";

const WS_URL = process.env.NEXT_PUBLIC_WS_URL || "ws://localhost:3000";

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

export type ClientMessage =
    | ClientMoveMessage
    | ClientResignMessage
    | ClientGetStateMessage
    | ClientRollDiceMessage;

export interface ClientRollDiceMessage {
    type: "RollDice";
    player_id: string;
}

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

export type ConnectionStatus = "connecting" | "connected" | "disconnected" | "error";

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
    const [status, setStatus] = useState<ConnectionStatus>("disconnected");
    const [lastMessage, setLastMessage] = useState<ServerMessage | null>(null);

    // Use refs for callbacks to avoid reconnection loops
    const onMessageRef = useRef(onMessage);
    const onConnectRef = useRef(onConnect);
    const onDisconnectRef = useRef(onDisconnect);

    // Keep refs up to date
    useEffect(() => { onMessageRef.current = onMessage; }, [onMessage]);
    useEffect(() => { onConnectRef.current = onConnect; }, [onConnect]);
    useEffect(() => { onDisconnectRef.current = onDisconnect; }, [onDisconnect]);

    const connect = useCallback(() => {
        if (wsRef.current?.readyState === WebSocket.OPEN) return;
        // Close any existing connection
        if (wsRef.current) {
            wsRef.current.close();
            wsRef.current = null;
        }

        setStatus("connecting");
        const url = `${WS_URL}/ws/game/${gameId}`;
        console.log("[WS] Connecting to:", url);
        const ws = new WebSocket(url);

        ws.onopen = () => {
            console.log("[WS] Connected!");
            setStatus("connected");
            onConnectRef.current?.();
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
            setStatus("disconnected");
            onDisconnectRef.current?.();

            if (autoReconnect && event.code !== 1000) {
                console.log("[WS] Will reconnect in 3s...");
                reconnectTimeoutRef.current = setTimeout(() => {
                    connect();
                }, 3000);
            }
        };

        ws.onerror = (event) => {
            console.error("[WS] Error:", event);
            setStatus("error");
        };

        wsRef.current = ws;
    }, [gameId, autoReconnect]); // Only depends on gameId, not callbacks!

    const disconnect = useCallback(() => {
        if (reconnectTimeoutRef.current) {
            clearTimeout(reconnectTimeoutRef.current);
        }
        wsRef.current?.close(1000, "User disconnect");
        wsRef.current = null;
        setStatus("disconnected");
    }, []);

    const sendMessage = useCallback((msg: ClientMessage) => {
        if (wsRef.current?.readyState === WebSocket.OPEN) {
            const json = JSON.stringify(msg);
            console.log("[WS] Sending:", msg.type, json);
            wsRef.current.send(json);
        } else {
            console.warn("[WS] Not connected, cannot send:", msg);
        }
    }, []);

    const sendMove = useCallback(
        (playerId: string, from: string, to: string, promotion?: string) => {
            sendMessage({
                type: "MakeMove",
                player_id: playerId,
                from,
                to,
                promotion,
            });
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

    // Cleanup on unmount
    useEffect(() => {
        return () => {
            disconnect();
        };
    }, [disconnect]);

    return {
        status,
        lastMessage,
        connect,
        disconnect,
        sendMessage,
        sendMove,
        sendResign,
        requestState,
        sendRollDice,
    };
}
