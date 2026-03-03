"use client";

import { useState, useCallback, useEffect } from "react";
import { useSearchParams } from "next/navigation";
import styles from "./page.module.css";
import { usePlayerId } from "@/lib/usePlayerId";
import { useGameWebSocket, type ServerMessage } from "@/lib/useWebSocket";
import ConnectionBanner from "@/components/ConnectionBanner";
import { createGame, getGame, getUserInfo } from "@/lib/api";

// ─── Chess Types ─────────────────────────────────────
type PieceType = "K" | "Q" | "R" | "B" | "N" | "P";
type PieceColor = "white" | "black";

interface Piece {
    type: PieceType;
    color: PieceColor;
}

type Board = (Piece | null)[][];

const PIECE_SYMBOLS: Record<PieceColor, Record<PieceType, string>> = {
    white: { K: "♔", Q: "♕", R: "♖", B: "♗", N: "♘", P: "♙" },
    black: { K: "♚", Q: "♛", R: "♜", B: "♝", N: "♞", P: "♟" },
};

function initialBoard(): Board {
    const board: Board = Array.from({ length: 8 }, () => Array(8).fill(null));
    const backRank: PieceType[] = ["R", "N", "B", "Q", "K", "B", "N", "R"];
    for (let col = 0; col < 8; col++) {
        board[0][col] = { type: backRank[col], color: "white" };
        board[1][col] = { type: "P", color: "white" };
        board[6][col] = { type: "P", color: "black" };
        board[7][col] = { type: backRank[col], color: "black" };
    }
    return board;
}

function squareToAlg(row: number, col: number): string {
    return `${String.fromCharCode(97 + col)}${row + 1}`;
}

function algToSquare(alg: string): [number, number] {
    return [parseInt(alg[1]) - 1, alg.charCodeAt(0) - 97];
}

// Parse UCI move string like "e2e4" into from/to algebraic
function parseUCI(uci: string): { from: string; to: string; promotion?: string } {
    return {
        from: uci.slice(0, 2),
        to: uci.slice(2, 4),
        promotion: uci.length > 4 ? uci[4] : undefined,
    };
}

// Parse server board (2D array of strings like "wK", "bP", "") into frontend Board
const PIECE_MAP: Record<string, PieceType> = {
    K: "K", Q: "Q", R: "R", B: "B", N: "N", P: "P",
};
function parseServerBoard(serverBoard: string[][]): Board {
    const board: Board = Array.from({ length: 8 }, () => Array(8).fill(null));
    for (let row = 0; row < 8; row++) {
        for (let col = 0; col < 8; col++) {
            const cell = serverBoard[row]?.[col];
            if (cell && cell.length === 2) {
                const color: PieceColor = cell[0] === "w" ? "white" : "black";
                const pieceType = PIECE_MAP[cell[1]];
                if (pieceType) {
                    board[row][col] = { type: pieceType, color };
                }
            }
        }
    }
    return board;
}

// ─── Component ───────────────────────────────────────
export default function ChessPage() {
    const searchParams = useSearchParams();
    const gameId = searchParams.get("id");
    const playerId = usePlayerId();

    const [board, setBoard] = useState<Board>(initialBoard);
    const [selected, setSelected] = useState<[number, number] | null>(null);
    const [turn, setTurn] = useState<PieceColor>("white");
    const [moveHistory, setMoveHistory] = useState<string[]>([]);
    const [gameStatus, setGameStatus] = useState<string>("En attente");
    const [legalMoves, setLegalMoves] = useState<string[]>([]);
    const [legalTargets, setLegalTargets] = useState<Set<string>>(new Set());
    const [capturedWhite, setCapturedWhite] = useState<string[]>([]);
    const [capturedBlack, setCapturedBlack] = useState<string[]>([]);
    const [lastMove, setLastMove] = useState<{ from: [number, number]; to: [number, number] } | null>(null);
    const [wsMessage, setWsMessage] = useState<string>("");
    const [isOnline, setIsOnline] = useState(false);
    const [whitePlayer, setWhitePlayer] = useState<{ name: string; elo: number }>({ name: "Joueur Blanc", elo: 1200 });
    const [blackPlayer, setBlackPlayer] = useState<{ name: string; elo: number }>({ name: "Joueur Noir", elo: 1200 });

    // Fetch player names when game is loaded
    useEffect(() => {
        if (!gameId) return;
        (async () => {
            try {
                const game = await getGame(gameId);
                if (game.player_white) {
                    const info = await getUserInfo(game.player_white);
                    setWhitePlayer({ name: info.username, elo: info.elo_rating });
                }
                if (game.player_black) {
                    const info = await getUserInfo(game.player_black);
                    setBlackPlayer({ name: info.username, elo: info.elo_rating });
                }
            } catch { /* ignore — names will stay default */ }
        })();
    }, [gameId]);

    // WebSocket message handler
    const handleWsMessage = useCallback((msg: ServerMessage) => {
        console.log("[Chess] WS message:", msg.type, msg);
        switch (msg.type) {
            case "GameState":
                setTurn(msg.turn.toLowerCase() === "white" ? "white" : "black");
                setGameStatus(msg.status);
                setLegalMoves(msg.legal_moves);
                setMoveHistory(msg.move_history);
                // Sync board from server
                if (msg.board && msg.board.length === 8) {
                    console.log("[Chess] Updating board from server", msg.board[0]);
                    setBoard(parseServerBoard(msg.board));
                }
                setWsMessage(`Tour: ${msg.turn} | ${msg.legal_moves.length} coups légaux`);
                break;

            case "MoveAccepted":
                console.log("[Chess] Move accepted:", msg.notation);
                setWsMessage(`✅ Coup accepté: ${msg.notation}`);
                setGameStatus(msg.status);
                break;

            case "MoveRejected":
                console.log("[Chess] Move rejected:", msg.reason);
                setWsMessage(`❌ Coup rejeté: ${msg.reason}`);
                break;

            case "GameOver":
                setGameStatus(msg.status);
                setWsMessage(`🏆 Partie terminée: ${msg.status}`);
                break;

            case "Error":
                console.warn("[Chess] WS Error:", msg.message);
                setWsMessage(`⚠️ ${msg.message}`);
                break;
        }
    }, []);

    const { status: connStatus, connect, sendMove, sendResign, requestState, reconnectAttempt, maxReconnectAttempts } = useGameWebSocket({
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

    // Update legal targets when a piece is selected
    useEffect(() => {
        if (selected && legalMoves.length > 0) {
            const [sRow, sCol] = selected;
            const fromAlg = squareToAlg(sRow, sCol);
            const targets = new Set<string>();
            for (const move of legalMoves) {
                const parsed = parseUCI(move);
                if (parsed.from === fromAlg) {
                    targets.add(parsed.to);
                }
            }
            setLegalTargets(targets);
        } else {
            setLegalTargets(new Set());
        }
    }, [selected, legalMoves]);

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

                if (selectedPiece) {
                    const fromAlg = squareToAlg(sRow, sCol);
                    const toAlg = squareToAlg(row, col);

                    // If online, send move via WebSocket
                    if (isOnline && playerId) {
                        // Check promotion
                        let promotion: string | undefined;
                        if (
                            selectedPiece.type === "P" &&
                            ((selectedPiece.color === "white" && row === 7) ||
                                (selectedPiece.color === "black" && row === 0))
                        ) {
                            promotion = "q"; // Auto-promote to queen for now
                        }
                        sendMove(playerId, fromAlg, toAlg, promotion);
                        console.log("[Chess] Sent move:", fromAlg, "->", toAlg, "promo:", promotion);
                    } else {
                        // Offline mode — local move
                        const newBoard = board.map((r) => [...r]);

                        if (piece && piece.color !== turn) {
                            const symbol = PIECE_SYMBOLS[piece.color][piece.type];
                            if (piece.color === "white") {
                                setCapturedWhite((prev) => [...prev, symbol]);
                            } else {
                                setCapturedBlack((prev) => [...prev, symbol]);
                            }
                        }

                        newBoard[row][col] = selectedPiece;
                        newBoard[sRow][sCol] = null;

                        if (
                            selectedPiece.type === "P" &&
                            ((selectedPiece.color === "white" && row === 7) ||
                                (selectedPiece.color === "black" && row === 0))
                        ) {
                            newBoard[row][col] = { type: "Q", color: selectedPiece.color };
                        }

                        const notation = `${fromAlg}-${toAlg}`;
                        setMoveHistory((prev) => [...prev, notation]);
                        setLastMove({ from: [sRow, sCol], to: [row, col] });
                        setBoard(newBoard);
                        setTurn(turn === "white" ? "black" : "white");
                    }
                    setSelected(null);
                }
            } else {
                if (piece && piece.color === turn) {
                    setSelected([row, col]);
                }
            }
        },
        [board, selected, turn, isOnline, playerId, sendMove, requestState]
    );

    const resetGame = () => {
        setBoard(initialBoard());
        setSelected(null);
        setTurn("white");
        setMoveHistory([]);
        setGameStatus("En cours");
        setCapturedWhite([]);
        setCapturedBlack([]);
        setLastMove(null);
        setLegalMoves([]);
        setLegalTargets(new Set());
    };

    const handleCreateAndPlay = async () => {
        if (!playerId) return;
        try {
            const res = await createGame({
                game_type: "Chess",
                duel_mode: "HumanVsHuman",
                player_id: playerId,
                stake_amount: 50,
            });
            window.location.href = `/games/chess?id=${res.game_id}`;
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
                {/* Left Sidebar */}
                <aside className={styles.sidebar}>
                    <div className={styles.gameInfo}>
                        <h1>♟️ Échecs</h1>
                        <div className={styles.statusBadge}>
                            <span className={`badge ${gameStatus === "InProgress" || gameStatus === "En cours" ? "badge-success" : "badge-gold"}`}>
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
                        <div className={styles.wsMessage}>
                            <p>{wsMessage}</p>
                        </div>
                    )}

                    {/* Player Cards */}
                    <div className={styles.playerCard}>
                        <div className={styles.playerAvatar}>♚</div>
                        <div>
                            <div className={styles.playerName}>{blackPlayer.name}</div>
                            <div className={styles.playerElo}>ELO: {blackPlayer.elo}</div>
                        </div>
                        {turn === "black" && <div className={styles.turnIndicator} />}
                    </div>

                    <div className={styles.capturedPieces}>
                        {capturedBlack.length > 0 && (
                            <span className={styles.captured}>{capturedBlack.join(" ")}</span>
                        )}
                    </div>

                    <div className={styles.boardSpacer} />

                    <div className={styles.capturedPieces}>
                        {capturedWhite.length > 0 && (
                            <span className={styles.captured}>{capturedWhite.join(" ")}</span>
                        )}
                    </div>

                    <div className={styles.playerCard}>
                        <div className={styles.playerAvatar}>♔</div>
                        <div>
                            <div className={styles.playerName}>{whitePlayer.name}</div>
                            <div className={styles.playerElo}>ELO: {whitePlayer.elo}</div>
                        </div>
                        {turn === "white" && <div className={styles.turnIndicator} />}
                    </div>

                    {/* Controls */}
                    <div className={styles.controls}>
                        {!gameId ? (
                            <button className="btn btn-primary" onClick={handleCreateAndPlay} style={{ width: "100%" }}>
                                ⚔️ Créer un Duel
                            </button>
                        ) : (
                            <button className="btn btn-primary" onClick={() => requestState()} style={{ width: "100%" }}>
                                🔄 Rafraîchir l&apos;État
                            </button>
                        )}
                        <button className="btn btn-secondary" onClick={resetGame} style={{ width: "100%" }}>
                            🔄 Nouvelle Partie (Local)
                        </button>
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
                                const isLight = (row + col) % 2 === 0;
                                const isSelected = selected?.[0] === row && selected?.[1] === col;
                                const isLastFrom = lastMove?.from[0] === row && lastMove?.from[1] === col;
                                const isLastTo = lastMove?.to[0] === row && lastMove?.to[1] === col;
                                const squareAlg = squareToAlg(row, col);
                                const isLegalTarget = legalTargets.has(squareAlg);

                                return (
                                    <div
                                        key={`${row}-${col}`}
                                        className={`${styles.square} ${isLight ? styles.light : styles.dark} ${isSelected ? styles.selected : ""
                                            } ${isLastFrom || isLastTo ? styles.lastMove : ""}`}
                                        onClick={() => handleSquareClick(row, col)}
                                    >
                                        {col === 0 && <span className={styles.rankLabel}>{row + 1}</span>}
                                        {row === 0 && (
                                            <span className={styles.fileLabel}>
                                                {String.fromCharCode(97 + col)}
                                            </span>
                                        )}
                                        {isLegalTarget && !piece && (
                                            <span className={styles.legalDot} />
                                        )}
                                        {isLegalTarget && piece && (
                                            <span className={styles.legalCapture} />
                                        )}
                                        {piece && (
                                            <span
                                                className={`${styles.piece} ${piece.color === "white" ? styles.whitePiece : styles.blackPiece
                                                    }`}
                                            >
                                                {PIECE_SYMBOLS[piece.color][piece.type]}
                                            </span>
                                        )}
                                    </div>
                                );
                            });
                        })}
                    </div>
                </div>

                {/* Right Sidebar — Move History */}
                <aside className={styles.historySidebar}>
                    <h3 className={styles.historyTitle}>📜 Historique</h3>
                    {legalMoves.length > 0 && (
                        <div className={styles.legalCount}>
                            {legalMoves.length} coups légaux
                        </div>
                    )}
                    <div className={styles.moveList}>
                        {moveHistory.length === 0 ? (
                            <p className={styles.emptyHistory}>Aucun coup joué</p>
                        ) : (
                            moveHistory.map((move, i) => (
                                <div key={i} className={styles.moveEntry}>
                                    <span className={styles.moveNumber}>{Math.floor(i / 2) + 1}.</span>
                                    <span className={styles.moveNotation}>{move}</span>
                                </div>
                            ))
                        )}
                    </div>
                </aside>
            </div>
        </div>
    );
}
