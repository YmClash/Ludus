"use client";

import { useState, useCallback } from "react";
import styles from "./page.module.css";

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

// ─── Component ───────────────────────────────────────
export default function CheckersPage() {
    const [board, setBoard] = useState<Board>(initialBoard);
    const [selected, setSelected] = useState<[number, number] | null>(null);
    const [turn, setTurn] = useState<CheckerColor>("red");
    const [moveHistory, setMoveHistory] = useState<string[]>([]);
    const [lastMove, setLastMove] = useState<{ from: [number, number]; to: [number, number] } | null>(null);

    const toNotation = (row: number, col: number) =>
        `${String.fromCharCode(97 + col)}${row + 1}`;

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

                // Check if target is a dark square and empty
                if ((row + col) % 2 === 1 && !piece && selectedPiece) {
                    const dr = row - sRow;
                    const dc = col - sCol;

                    // Simple move (1 diagonal)
                    if (Math.abs(dr) === 1 && Math.abs(dc) === 1) {
                        // Regular pieces can only move forward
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

                        // Kinging
                        if (
                            (selectedPiece.color === "red" && row === 7) ||
                            (selectedPiece.color === "black" && row === 0)
                        ) {
                            newBoard[row][col] = { ...selectedPiece, isKing: true };
                        }

                        setMoveHistory((prev) => [...prev, `${toNotation(sRow, sCol)}-${toNotation(row, col)}`]);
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

                            // Kinging
                            if (
                                (selectedPiece.color === "red" && row === 7) ||
                                (selectedPiece.color === "black" && row === 0)
                            ) {
                                newBoard[row][col] = { ...selectedPiece, isKing: true };
                            }

                            setMoveHistory((prev) => [...prev, `${toNotation(sRow, sCol)}x${toNotation(row, col)}`]);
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
        [board, selected, turn]
    );

    const resetGame = () => {
        setBoard(initialBoard());
        setSelected(null);
        setTurn("red");
        setMoveHistory([]);
        setLastMove(null);
    };

    return (
        <div className={styles.page}>
            <div className={styles.gameLayout}>
                {/* Sidebar */}
                <aside className={styles.sidebar}>
                    <div className={styles.gameInfo}>
                        <h1>🔴 Dames</h1>
                        <span className="badge badge-success">En cours</span>
                    </div>

                    <div className={styles.playerCard}>
                        <span className={styles.playerIcon}>⚫</span>
                        <div>
                            <div className={styles.playerName}>Joueur Noir</div>
                            <div className={styles.playerPieces}>{countPieces(board, "black")} pièces</div>
                        </div>
                        {turn === "black" && <div className={styles.turnDot} />}
                    </div>

                    <div className={styles.playerCard}>
                        <span className={styles.playerIcon}>🔴</span>
                        <div>
                            <div className={styles.playerName}>Joueur Rouge</div>
                            <div className={styles.playerPieces}>{countPieces(board, "red")} pièces</div>
                        </div>
                        {turn === "red" && <div className={styles.turnDot} />}
                    </div>

                    <div className={styles.controls}>
                        <button className="btn btn-primary" onClick={resetGame} style={{ width: "100%" }}>
                            🔄 Nouvelle Partie
                        </button>
                        <button className="btn btn-danger" style={{ width: "100%" }}>
                            🏳️ Abandonner
                        </button>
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
