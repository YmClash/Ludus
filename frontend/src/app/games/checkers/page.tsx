"use client";

import { useState, useCallback, useEffect } from "react";
import { useSearchParams } from "next/navigation";
import styles from "./page.module.css";
import { usePlayerId } from "@/lib/usePlayerId";
import { useGameWebSocket, type ServerMessage } from "@/lib/useWebSocket";
import ConnectionBanner from "@/components/ConnectionBanner";
import { createGame, getGame, getUserInfo } from "@/lib/api";

// ─── Checkers Types ──────────────────────────────────
type CheckerColor = "red" | "black";

interface CheckerPiece {
    color: CheckerColor;
    isKing: boolean;
}

type Board = (CheckerPiece | null)[][];

function initialBoard(): Board {
    const board: Board = Array.from({ length: 8 }, () => Array(8).fill(null));
    // Red pieces on rows 0-2 (bottom)
    for (let row = 0; row < 3; row++) {
        for (let col = 0; col < 8; col++) {
            if ((row + col) % 2 === 1) {
                board[row][col] = { color: "red", isKing: false };
            }
        }
    }
    // Black pieces on rows 5-7 (top)
    for (let row = 5; row < 8; row++) {
        for (let col = 0; col < 8; col++) {
            if ((row + col) % 2 === 1) {
                board[row][col] = { color: "black", isKing: false };
            }
        }
    }
    return board;
}

function pieceSymbol(piece: CheckerPiece): string {
    if (piece.isKing) return piece.color === "red" ? "👑" : "♛";
    return piece.color === "red" ? "🔴" : "⚫";
}

function countPieces(board: Board, color: CheckerColor): number {
    return board.flat().filter((p) => p?.color === color).length;
}

// Parse server board ("r","b","R","B","") into frontend Board
function parseServerBoard(serverBoard: string[][]): Board {
    const board: Board = Array.from({ length: 8 }, () => Array(8).fill(null));
    for (let row = 0; row < 8; row++) {
        for (let col = 0; col < 8; col++) {
            const cell = serverBoard[row]?.[col];
            if (cell === "r") board[row][col] = { color: "red", isKing: false };
            else if (cell === "R") board[row][col] = { color: "red", isKing: true };
            else if (cell === "b") board[row][col] = { color: "black", isKing: false };
            else if (cell === "B") board[row][col] = { color: "black", isKing: true };
        }
    }
    return board;
}

function squareToNotation(row: number, col: number): string {
    return `${String.fromCharCode(97 + col)}${row + 1}`;
}

// ─── Component ───────────────────────────────────────
export default function CheckersPage() {
    const searchParams = useSearchParams();
    const gameId = searchParams.get("id");
    const playerId = usePlayerId();

    const [board, setBoard] = useState<Board>(initialBoard);
    const [selected, setSelected] = useState<[number, number] | null>(null);
    const [turn, setTurn] = useState<CheckerColor>("red");
    const [moveHistory, setMoveHistory] = useState<string[]>([]);
    const [lastMove, setLastMove] = useState<{ from: [number, number]; to: [number, number] } | null>(null);
    const [gameStatus, setGameStatus] = useState<string>("En attente");
    const [legalMoves, setLegalMoves] = useState<string[]>([]);
    const [wsMessage, setWsMessage] = useState<string>("");
    const [isOnline, setIsOnline] = useState(false);
    const [redPlayer, setRedPlayer] = useState<{ name: string; elo: number }>({ name: "Joueur Rouge", elo: 1200 });
    const [blackPlayer, setBlackPlayer] = useState<{ name: string; elo: number }>({ name: "Joueur Noir", elo: 1200 });

    // Fetch player names when game is loaded
    useEffect(() => {
        if (!gameId) return;
        (async () => {
            try {
                const game = await getGame(gameId);
                if (game.player_white) {
                    const info = await getUserInfo(game.player_white);
                    setRedPlayer({ name: info.username, elo: info.elo_rating });
                }
                if (game.player_black) {
                    const info = await getUserInfo(game.player_black);
                    setBlackPlayer({ name: info.username, elo: info.elo_rating });
                }
            } catch { /* names stay default */ }
        })();
    }, [gameId]);

    // WebSocket message handler
    const handleWsMessage = useCallback((msg: ServerMessage) => {
        console.log("[Checkers] WS message:", msg.type, msg);
        switch (msg.type) {
            case "GameState":
                setTurn(msg.turn.toLowerCase() === "red" ? "red" : "black");
                setGameStatus(msg.status);
                setLegalMoves(msg.legal_moves);
                setMoveHistory(msg.move_history);
                if (msg.board && msg.board.length === 8) {
                    console.log("[Checkers] Updating board from server");
                    setBoard(parseServerBoard(msg.board));
                }
                setWsMessage(`Tour: ${msg.turn} | ${msg.legal_moves.length} coups légaux`);
                break;

            case "MoveAccepted":
                console.log("[Checkers] Move accepted:", msg.notation);
                setWsMessage(`✅ Coup accepté: ${msg.notation}`);
                setGameStatus(msg.status);
                break;

            case "MoveRejected":
                console.log("[Checkers] Move rejected:", msg.reason);
                setWsMessage(`❌ Coup rejeté: ${msg.reason}`);
                break;

            case "GameOver":
                setGameStatus(msg.status);
                setWsMessage(`🏆 Partie terminée: ${msg.status}`);
                break;

            case "Error":
                console.warn("[Checkers] WS Error:", msg.message);
                setWsMessage(`⚠️ ${msg.message}`);
                break;
        }
    }, []);

    const { status: connStatus, connect, sendMove, sendResign, reconnectAttempt, maxReconnectAttempts } = useGameWebSocket({
        gameId: gameId || "offline",
        onMessage: handleWsMessage,
        onConnect: () => {
            setIsOnline(true);
            setWsMessage("🟢 Connecté au serveur");
        },
        onDisconnect: () => {
            setIsOnline(false);
            setWsMessage("🔴 Déconnecté");
        },
        autoReconnect: true,
    });

    // Connect to WS when we have a game ID
    useEffect(() => {
        if (gameId && playerId) {
            connect();
        }
    }, [gameId, playerId, connect]);

    const handleSquareClick = useCallback(
        (row: number, col: number) => {
            const piece = board[row][col];

            if (selected) {
                const [sRow, sCol] = selected;
                const selectedPiece = board[sRow][sCol];

                if (sRow === row && sCol === col) {
                    setSelected(null);
                    return;
                }

                if (piece && piece.color === turn) {
                    setSelected([row, col]);
                    return;
                }

                // If online, send move via WebSocket
                if (isOnline && playerId && selectedPiece) {
                    const fromAlg = squareToNotation(sRow, sCol);
                    const toAlg = squareToNotation(row, col);
                    sendMove(playerId, fromAlg, toAlg);
                    console.log("[Checkers] Sent move:", fromAlg, "->", toAlg);
                    setSelected(null);
                    return;
                }

                // Offline mode — local move
                if ((row + col) % 2 === 1 && !piece && selectedPiece) {
                    const dr = row - sRow;
                    const dc = col - sCol;

                    // Simple move (1 diagonal)
                    if (Math.abs(dr) === 1 && Math.abs(dc) === 1) {
                        if (!selectedPiece.isKing) {
                            const forward = selectedPiece.color === "red" ? 1 : -1;
                            if (dr !== forward) {
                                setSelected(null);
                                return;
                            }
                        }
                        const newBoard = board.map((r) => [...r]);
                        newBoard[row][col] = selectedPiece;
                        newBoard[sRow][sCol] = null;

                        if (
                            (selectedPiece.color === "red" && row === 7) ||
                            (selectedPiece.color === "black" && row === 0)
                        ) {
                            newBoard[row][col] = { ...selectedPiece, isKing: true };
                        }

                        setMoveHistory((prev) => [...prev, `${squareToNotation(sRow, sCol)}-${squareToNotation(row, col)}`]);
                        setLastMove({ from: [sRow, sCol], to: [row, col] });
                        setBoard(newBoard);
                        setTurn(turn === "red" ? "black" : "red");
                        setSelected(null);
                        return;
                    }

                    // Jump (2 diagonal)
                    if (Math.abs(dr) === 2 && Math.abs(dc) === 2) {
                        const midRow = sRow + dr / 2;
                        const midCol = sCol + dc / 2;
                        const midPiece = board[midRow][midCol];

                        if (midPiece && midPiece.color !== turn) {
                            if (!selectedPiece.isKing) {
                                const forward = selectedPiece.color === "red" ? 1 : -1;
                                if (Math.sign(dr) !== forward) {
                                    setSelected(null);
                                    return;
                                }
                            }

                            const newBoard = board.map((r) => [...r]);
                            newBoard[row][col] = selectedPiece;
                            newBoard[sRow][sCol] = null;
                            newBoard[midRow][midCol] = null;

                            if (
                                (selectedPiece.color === "red" && row === 7) ||
                                (selectedPiece.color === "black" && row === 0)
                            ) {
                                newBoard[row][col] = { ...selectedPiece, isKing: true };
                            }

                            setMoveHistory((prev) => [...prev, `${squareToNotation(sRow, sCol)}x${squareToNotation(row, col)}`]);
                            setLastMove({ from: [sRow, sCol], to: [row, col] });
                            setBoard(newBoard);
                            setTurn(turn === "red" ? "black" : "red");
                            setSelected(null);
                            return;
                        }
                    }
                }
                setSelected(null);
            } else {
                if (piece && piece.color === turn) {
                    setSelected([row, col]);
                }
            }
        },
        [board, selected, turn, isOnline, playerId, sendMove]
    );

    const resetGame = () => {
        setBoard(initialBoard());
        setSelected(null);
        setTurn("red");
        setMoveHistory([]);
        setLastMove(null);
        setLegalMoves([]);
    };

    const handleCreateAndPlay = async () => {
        if (!playerId) return;
        try {
            const res = await createGame({
                game_type: "Checkers",
                duel_mode: "HumanVsHuman",
                player_id: playerId,
                stake_amount: 50,
            });
            window.location.href = `/games/checkers?id=${res.game_id}`;
        } catch (e) {
            setWsMessage(`⚠️ ${e instanceof Error ? e.message : "Erreur"}`);
        }
    };

    return (
        <div className={styles.page}>
            <ConnectionBanner
                status={connStatus}
                reconnectAttempt={reconnectAttempt}
                maxAttempts={maxReconnectAttempts}
                onManualRetry={connect}
            />
            <div className={styles.gameLayout}>
                {/* Sidebar */}
                <aside className={styles.sidebar}>
                    <div className={styles.gameInfo}>
                        <h1>🔴 Dames</h1>
                        <div>
                            <span className={`badge ${gameStatus === "InProgress" ? "badge-success" : "badge-gold"}`}>
                                {gameStatus}
                            </span>
                            {gameId && (
                                <span
                                    className={`badge ${connStatus === "connected" ? "badge-success" : "badge-info"}`}
                                    style={{ marginLeft: "0.5rem" }}
                                >
                                    {connStatus === "connected" ? "🟢 En ligne" : "🔴 Hors ligne"}
                                </span>
                            )}
                        </div>
                    </div>

                    {/* WS Message */}
                    {wsMessage && (
                        <div style={{ padding: "0.5rem", background: "rgba(212,175,55,0.1)", borderRadius: "8px", marginBottom: "1rem", fontSize: "0.85rem" }}>
                            <p style={{ margin: 0 }}>{wsMessage}</p>
                        </div>
                    )}

                    <div className={styles.playerCard}>
                        <span className={styles.playerIcon}>⚫</span>
                        <div>
                            <div className={styles.playerName}>{blackPlayer.name}</div>
                            <div className={styles.playerPieces}>{countPieces(board, "black")} pièces | ELO: {blackPlayer.elo}</div>
                        </div>
                        {turn === "black" && <div className={styles.turnDot} />}
                    </div>

                    <div className={styles.playerCard}>
                        <span className={styles.playerIcon}>🔴</span>
                        <div>
                            <div className={styles.playerName}>{redPlayer.name}</div>
                            <div className={styles.playerPieces}>{countPieces(board, "red")} pièces | ELO: {redPlayer.elo}</div>
                        </div>
                        {turn === "red" && <div className={styles.turnDot} />}
                    </div>

                    <div className={styles.controls}>
                        {!gameId ? (
                            <button className="btn btn-primary" onClick={handleCreateAndPlay} style={{ width: "100%" }}>
                                ⚔️ Créer un Duel
                            </button>
                        ) : (
                            <button className="btn btn-secondary" onClick={resetGame} style={{ width: "100%" }}>
                                🔄 Nouvelle Partie (Local)
                            </button>
                        )}
                        {gameId && (
                            <button
                                className="btn btn-danger"
                                onClick={() => playerId && sendResign(playerId)}
                                style={{ width: "100%" }}
                            >
                                🏳️ Abandonner
                            </button>
                        )}
                    </div>
                </aside>

                {/* Board */}
                <div className={styles.boardContainer}>
                    <div className={styles.board}>
                        {Array.from({ length: 8 }, (_, visualRow) => {
                            const row = 7 - visualRow;
                            return Array.from({ length: 8 }, (_, col) => {
                                const piece = board[row][col];
                                const isDark = (row + col) % 2 === 1;
                                const isSelected = selected?.[0] === row && selected?.[1] === col;
                                const isLast = (lastMove?.from[0] === row && lastMove?.from[1] === col) ||
                                    (lastMove?.to[0] === row && lastMove?.to[1] === col);

                                return (
                                    <div
                                        key={`${row}-${col}`}
                                        className={`${styles.square} ${isDark ? styles.darkSquare : styles.lightSquare} ${isSelected ? styles.selected : ""
                                            } ${isLast ? styles.lastMove : ""}`}
                                        onClick={() => isDark && handleSquareClick(row, col)}
                                    >
                                        {piece && (
                                            <span className={styles.piece}>{pieceSymbol(piece)}</span>
                                        )}
                                    </div>
                                );
                            });
                        })}
                    </div>
                </div>

                {/* History */}
                <aside className={styles.history}>
                    <h3>📜 Historique</h3>
                    {legalMoves.length > 0 && (
                        <div style={{ fontSize: "0.85rem", color: "var(--gold)", marginBottom: "0.5rem" }}>
                            {legalMoves.length} coups légaux
                        </div>
                    )}
                    <div className={styles.moveList}>
                        {moveHistory.length === 0 ? (
                            <p className={styles.empty}>Aucun coup joué</p>
                        ) : (
                            moveHistory.map((m, i) => (
                                <div key={i} className={styles.move}>
                                    <span className={styles.moveNum}>{i + 1}.</span>
                                    <span>{m}</span>
                                </div>
                            ))
                        )}
                    </div>
                </aside>
            </div>
        </div>
    );
}
