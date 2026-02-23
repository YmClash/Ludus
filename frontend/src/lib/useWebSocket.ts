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
    | ClientGetStateMessage;

/** Message from server → client */
export interface ServerGameState {
    type: "GameState";
    turn: string;
    status: string;
    legal_moves: string[];
    move_history: string[];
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

export type ServerMessage =
    | ServerGameState
    | ServerMoveAccepted
    | ServerMoveRejected
    | ServerGameOver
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

    const connect = useCallback(() => {
        if (wsRef.current?.readyState === WebSocket.OPEN) return;

        setStatus("connecting");
        const ws = new WebSocket(`${WS_URL}/ws/game/${gameId}`);

        ws.onopen = () => {
            setStatus("connected");
            onConnect?.();
        };

        ws.onmessage = (event) => {
            try {
                const msg: ServerMessage = JSON.parse(event.data);
                setLastMessage(msg);
                onMessage?.(msg);
            } catch (e) {
                console.error("Failed to parse WS message:", e);
            }
        };

        ws.onclose = () => {
            setStatus("disconnected");
            onDisconnect?.();

            if (autoReconnect) {
                reconnectTimeoutRef.current = setTimeout(() => {
                    connect();
                }, 3000);
            }
        };

        ws.onerror = () => {
            setStatus("error");
        };

        wsRef.current = ws;
    }, [gameId, onMessage, onConnect, onDisconnect, autoReconnect]);

    const disconnect = useCallback(() => {
        if (reconnectTimeoutRef.current) {
            clearTimeout(reconnectTimeoutRef.current);
        }
        wsRef.current?.close();
        wsRef.current = null;
        setStatus("disconnected");
    }, []);

    const sendMessage = useCallback((msg: ClientMessage) => {
        if (wsRef.current?.readyState === WebSocket.OPEN) {
            wsRef.current.send(JSON.stringify(msg));
        } else {
            console.warn("WebSocket not connected, cannot send:", msg);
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
    };
}
