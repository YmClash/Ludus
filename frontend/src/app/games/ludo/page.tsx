"use client";

import { useState, useCallback } from "react";
import styles from "./page.module.css";

// ─── Ludo Types ──────────────────────────────────────
type TokenState = "yard" | "track" | "home-stretch" | "home";

interface Token {
    state: TokenState;
    position: number;
}

interface Player {
    color: "red" | "blue";
    tokens: Token[];
}

function createPlayer(color: "red" | "blue"): Player {
    return {
        color,
        tokens: Array.from({ length: 4 }, () => ({
            state: "yard" as TokenState,
            position: 0,
        })),
    };
}

// The Ludo board is a 15x15 grid.
// Corners (0-5, 0-5), (0-5, 9-14), (9-14, 0-5), (9-14, 9-14) = yards
// Cross path = columns 6-8 and rows 6-8, spanning between yards
// Center (6-8, 6-8) = home triangle zone

// Map track positions to grid coordinates for Red (start=0) and Blue (start=13)
// The track goes clockwise around the cross

// Track cells: 52 positions around the board
// We define each cell's (row, col) on the 15x15 grid
const TRACK_CELLS: [number, number][] = [
    // Starting from Red's entry (col 6, going up from row 5)
    // Left arm going up (col 6, rows 5→0)
    [5, 6], // 0 - Red start ★
    [4, 6],
    [3, 6],
    [2, 6],
    [1, 6],
    [0, 6], // 5
    // Top edge going right (row 0, cols 7→8)
    [0, 7],
    [0, 8], // 7
    // Right column going down (col 8, rows 1→5)
    [1, 8], // 8 - Safe ★
    [2, 8],
    [3, 8],
    [4, 8],
    [5, 8], // 12
    // Top arm going right (row 6, cols 9→14)
    [6, 9], // 13 - Blue start ★
    [6, 10],
    [6, 11],
    [6, 12],
    [6, 13],
    [6, 14], // 18
    // Right edge going down (col 14, rows 7→8)
    [7, 14],
    [8, 14], // 20
    // Bottom going left (row 8, cols 13→9) - going down right column
    [8, 13], // 21 - Safe ★
    [8, 12],
    [8, 11],
    [8, 10],
    [8, 9], // 25
    // Green start area (row 9, cols 8→... going down)
    [9, 8], // 26 - Green start ★
    [10, 8],
    [11, 8],
    [12, 8],
    [13, 8],
    [14, 8], // 31
    // Bottom edge going left
    [14, 7],
    [14, 6], // 33
    // Left column going up
    [13, 6], // 34 - Safe ★
    [12, 6],
    [11, 6],
    [10, 6],
    [9, 6], // 38
    // Bottom arm going left (row 8, cols 5→0)
    [8, 5], // 39 - Yellow start ★
    [8, 4],
    [8, 3],
    [8, 2],
    [8, 1],
    [8, 0], // 44
    // Left edge going up
    [7, 0],
    [6, 0], // 46
    // Top going right (row 6, cols 1→5)
    [6, 1], // 47 - Safe ★
    [6, 2],
    [6, 3],
    [6, 4],
    [6, 5], // 51
];

// Red home stretch: row 7, cols 1→5 (+ col 6 is home)
const RED_HOME_STRETCH: [number, number][] = [
    [7, 1],
    [7, 2],
    [7, 3],
    [7, 4],
    [7, 5],
];

// Blue home stretch: rows 1→5, col 7
const BLUE_HOME_STRETCH: [number, number][] = [
    [1, 7],
    [2, 7],
    [3, 7],
    [4, 7],
    [5, 7],
];

const SAFE_SQUARES = new Set([0, 8, 13, 21, 26, 34, 39, 47]);

// ─── Component ───────────────────────────────────────
export default function LudoPage() {
    const [players, setPlayers] = useState<[Player, Player]>([
        createPlayer("red"),
        createPlayer("blue"),
    ]);
    const [currentPlayer, setCurrentPlayer] = useState(0);
    const [diceValue, setDiceValue] = useState<number | null>(null);
    const [isRolling, setIsRolling] = useState(false);
    const [moveHistory, setMoveHistory] = useState<string[]>([]);
    const [message, setMessage] = useState("🔴 Rouge commence — Lancez le dé !");

    const rollDice = useCallback(() => {
        if (isRolling) return;
        setIsRolling(true);
        let rolls = 0;
        const interval = setInterval(() => {
            setDiceValue(Math.floor(Math.random() * 6) + 1);
            rolls++;
            if (rolls >= 10) {
                clearInterval(interval);
                const finalValue = Math.floor(Math.random() * 6) + 1;
                setDiceValue(finalValue);
                setIsRolling(false);

                const color = currentPlayer === 0 ? "🔴 Rouge" : "🔵 Bleu";
                const hasTokenOnBoard = players[currentPlayer].tokens.some(
                    (t) => t.state === "track" || t.state === "home-stretch"
                );
                const hasTokenInYard = players[currentPlayer].tokens.some(
                    (t) => t.state === "yard"
                );

                if (finalValue !== 6 && !hasTokenOnBoard) {
                    setMessage(
                        `${color} a lancé ${finalValue}. Pas de pion en jeu — tour suivant.`
                    );
                    setTimeout(() => {
                        setCurrentPlayer((p) => 1 - p);
                        setDiceValue(null);
                        const next = currentPlayer === 0 ? "🔵 Bleu" : "🔴 Rouge";
                        setMessage(`${next} — Lancez le dé !`);
                    }, 1500);
                } else {
                    setMessage(
                        `${color} a lancé ${finalValue}. ${finalValue === 6 && hasTokenInYard ? "Sortez un pion ou avancez !" : "Choisissez un pion."}`
                    );
                }
            }
        }, 80);
    }, [isRolling, players, currentPlayer]);

    const handleTokenClick = useCallback(
        (tokenIndex: number) => {
            if (diceValue === null || isRolling) return;

            const newPlayers: [Player, Player] = [
                { ...players[0], tokens: [...players[0].tokens] },
                { ...players[1], tokens: [...players[1].tokens] },
            ];
            const token = { ...newPlayers[currentPlayer].tokens[tokenIndex] };
            const color = currentPlayer === 0 ? "🔴 Rouge" : "🔵 Bleu";

            if (token.state === "yard") {
                if (diceValue !== 6) return;
                token.state = "track";
                token.position = currentPlayer === 0 ? 0 : 13;
                setMessage(`${color} — Pion ${tokenIndex + 1} entre en jeu !`);
            } else if (token.state === "track") {
                token.position = (token.position + diceValue) % 52;
                setMessage(
                    `${color} — Pion ${tokenIndex + 1} avance de ${diceValue} cases.`
                );
            } else if (token.state === "home-stretch") {
                const newPos = token.position + diceValue;
                if (newPos === 5) {
                    token.state = "home";
                    setMessage(`${color} — Pion ${tokenIndex + 1} est arrivé ! 🎉`);
                } else if (newPos < 5) {
                    token.position = newPos;
                } else {
                    return;
                }
            } else {
                return;
            }

            newPlayers[currentPlayer].tokens[tokenIndex] = token;
            setPlayers(newPlayers);
            setMoveHistory((prev) => [
                ...prev,
                `${currentPlayer === 0 ? "R" : "B"}${tokenIndex + 1}+${diceValue}`,
            ]);

            if (newPlayers[currentPlayer].tokens.every((t) => t.state === "home")) {
                setMessage(
                    `🏆 ${color} a gagné ! Tous les pions sont à la maison !`
                );
                setDiceValue(null);
                return;
            }

            if (diceValue === 6) {
                setDiceValue(null);
                setMessage(`${color} a fait 6 — tour supplémentaire !`);
            } else {
                setDiceValue(null);
                setCurrentPlayer((p) => 1 - p);
                const next = currentPlayer === 0 ? "🔵 Bleu" : "🔴 Rouge";
                setMessage(`${next} — Lancez le dé !`);
            }
        },
        [diceValue, isRolling, players, currentPlayer]
    );

    const resetGame = () => {
        setPlayers([createPlayer("red"), createPlayer("blue")]);
        setCurrentPlayer(0);
        setDiceValue(null);
        setIsRolling(false);
        setMoveHistory([]);
        setMessage("🔴 Rouge commence — Lancez le dé !");
    };

    // Build token position map: grid_key → token info
    const tokenMap = new Map<
        string,
        { color: "red" | "blue"; indices: number[] }
    >();

    players.forEach((player, pi) => {
        player.tokens.forEach((token, ti) => {
            let gridPos: [number, number] | null = null;
            if (token.state === "track") {
                gridPos = TRACK_CELLS[token.position];
            } else if (token.state === "home-stretch") {
                const stretch = pi === 0 ? RED_HOME_STRETCH : BLUE_HOME_STRETCH;
                gridPos = stretch[token.position];
            }
            if (gridPos) {
                const key = `${gridPos[0]}-${gridPos[1]}`;
                const existing = tokenMap.get(key);
                if (existing) {
                    existing.indices.push(ti);
                } else {
                    tokenMap.set(key, { color: player.color, indices: [ti] });
                }
            }
        });
    });

    // Count tokens in yard
    const redYardTokens = players[0].tokens.filter(
        (t) => t.state === "yard"
    ).length;
    const blueYardTokens = players[1].tokens.filter(
        (t) => t.state === "yard"
    ).length;

    const diceEmojis = ["", "⚀", "⚁", "⚂", "⚃", "⚄", "⚅"];

    // Determine cell type for each position on 15x15 grid
    function getCellType(
        row: number,
        col: number
    ): {
        type:
        | "yard-red"
        | "yard-blue"
        | "yard-green"
        | "yard-yellow"
        | "track"
        | "home-red"
        | "home-blue"
        | "home-green"
        | "home-yellow"
        | "center"
        | "empty";
        trackIndex?: number;
        safe?: boolean;
        start?: "red" | "blue" | "green" | "yellow";
        homeStretchIndex?: number;
        homeStretchColor?: "red" | "blue";
    } {
        // Yards (corners)
        if (row < 6 && col < 6) return { type: "yard-red" };
        if (row < 6 && col > 8) return { type: "yard-green" };
        if (row > 8 && col < 6) return { type: "yard-blue" };
        if (row > 8 && col > 8) return { type: "yard-yellow" };

        // Center
        if (row >= 6 && row <= 8 && col >= 6 && col <= 8) return { type: "center" };

        // Track cells
        for (let i = 0; i < TRACK_CELLS.length; i++) {
            if (TRACK_CELLS[i][0] === row && TRACK_CELLS[i][1] === col) {
                const safe = SAFE_SQUARES.has(i);
                let start: "red" | "blue" | "green" | "yellow" | undefined;
                if (i === 0) start = "red";
                if (i === 13) start = "blue";
                if (i === 26) start = "green";
                if (i === 39) start = "yellow";
                return { type: "track", trackIndex: i, safe, start };
            }
        }

        // Home stretches
        for (let i = 0; i < RED_HOME_STRETCH.length; i++) {
            if (RED_HOME_STRETCH[i][0] === row && RED_HOME_STRETCH[i][1] === col) {
                return {
                    type: "home-red",
                    homeStretchIndex: i,
                    homeStretchColor: "red",
                };
            }
        }
        for (let i = 0; i < BLUE_HOME_STRETCH.length; i++) {
            if (
                BLUE_HOME_STRETCH[i][0] === row &&
                BLUE_HOME_STRETCH[i][1] === col
            ) {
                return {
                    type: "home-blue",
                    homeStretchIndex: i,
                    homeStretchColor: "blue",
                };
            }
        }

        return { type: "empty" };
    }

    const isClickable =
        currentPlayer !== null && diceValue !== null && !isRolling;

    return (
        <div className={styles.page}>
            <div className={styles.gameLayout}>
                {/* Sidebar */}
                <aside className={styles.sidebar}>
                    <div className={styles.gameInfo}>
                        <h1>🎲 Ludo</h1>
                        <span className="badge badge-success">En cours</span>
                    </div>

                    {/* Dice */}
                    <div className={styles.diceArea}>
                        <button
                            className={`${styles.diceBtn} ${isRolling ? styles.diceRolling : ""}`}
                            onClick={rollDice}
                            disabled={diceValue !== null || isRolling}
                        >
                            <span className={styles.diceValue}>
                                {diceValue ? diceEmojis[diceValue] : "🎲"}
                            </span>
                        </button>
                        <span className={styles.diceLabel}>
                            {diceValue ? `Résultat: ${diceValue}` : "Cliquez pour lancer"}
                        </span>
                    </div>

                    {/* Message */}
                    <div className={styles.messageBar}>
                        <p>{message}</p>
                    </div>

                    {/* Player cards */}
                    <div
                        className={`${styles.playerCard} ${styles.redCard}`}
                    >
                        <div className={styles.playerHead}>
                            <span className={styles.playerName}>🔴 Rouge</span>
                            {currentPlayer === 0 && <div className={styles.turnDot} />}
                        </div>
                        <div className={styles.tokenRow}>
                            {players[0].tokens.map((token, ti) => (
                                <button
                                    key={ti}
                                    className={`${styles.yardToken} ${styles.redToken} ${isClickable && currentPlayer === 0 ? styles.clickable : ""
                                        }`}
                                    onClick={() => currentPlayer === 0 && handleTokenClick(ti)}
                                    disabled={!isClickable || currentPlayer !== 0}
                                >
                                    {token.state === "yard"
                                        ? "🏠"
                                        : token.state === "home"
                                            ? "🏆"
                                            : `T${token.position}`}
                                </button>
                            ))}
                        </div>
                    </div>

                    <div
                        className={`${styles.playerCard} ${styles.blueCard}`}
                    >
                        <div className={styles.playerHead}>
                            <span className={styles.playerName}>🔵 Bleu</span>
                            {currentPlayer === 1 && <div className={styles.turnDot} />}
                        </div>
                        <div className={styles.tokenRow}>
                            {players[1].tokens.map((token, ti) => (
                                <button
                                    key={ti}
                                    className={`${styles.yardToken} ${styles.blueTokenBtn} ${isClickable && currentPlayer === 1 ? styles.clickable : ""
                                        }`}
                                    onClick={() => currentPlayer === 1 && handleTokenClick(ti)}
                                    disabled={!isClickable || currentPlayer !== 1}
                                >
                                    {token.state === "yard"
                                        ? "🏠"
                                        : token.state === "home"
                                            ? "🏆"
                                            : `T${token.position}`}
                                </button>
                            ))}
                        </div>
                    </div>

                    <div className={styles.controls}>
                        <button
                            className="btn btn-primary"
                            onClick={resetGame}
                            style={{ width: "100%" }}
                        >
                            🔄 Nouvelle Partie
                        </button>
                    </div>
                </aside>

                {/* Board */}
                <div className={styles.boardContainer}>
                    <div className={styles.board}>
                        {Array.from({ length: 15 }, (_, row) =>
                            Array.from({ length: 15 }, (_, col) => {
                                const cell = getCellType(row, col);
                                const key = `${row}-${col}`;
                                const tokenInfo = tokenMap.get(key);

                                // Yard cells — show token circles in a 2x2 grid inside each yard
                                if (cell.type.startsWith("yard-")) {
                                    const yardColor = cell.type.replace("yard-", "");
                                    // Only render the yard "base" area (inner square)
                                    const isRedYardBase =
                                        yardColor === "red" &&
                                        row >= 1 &&
                                        row <= 4 &&
                                        col >= 1 &&
                                        col <= 4;
                                    const isBlueYardBase =
                                        yardColor === "blue" &&
                                        row >= 10 &&
                                        row <= 13 &&
                                        col >= 1 &&
                                        col <= 4;
                                    const isGreenYardBase =
                                        yardColor === "green" &&
                                        row >= 1 &&
                                        row <= 4 &&
                                        col >= 10 &&
                                        col <= 13;
                                    const isYellowYardBase =
                                        yardColor === "yellow" &&
                                        row >= 10 &&
                                        row <= 13 &&
                                        col >= 10 &&
                                        col <= 13;

                                    // Token positions in yard
                                    const showRedToken =
                                        yardColor === "red" &&
                                        ((row === 1 && col === 1) ||
                                            (row === 1 && col === 4) ||
                                            (row === 4 && col === 1) ||
                                            (row === 4 && col === 4));
                                    const showBlueToken =
                                        yardColor === "blue" &&
                                        ((row === 10 && col === 1) ||
                                            (row === 10 && col === 4) ||
                                            (row === 13 && col === 1) ||
                                            (row === 13 && col === 4));

                                    let yardTokenIdx = -1;
                                    if (showRedToken) {
                                        const positions = [
                                            [1, 1],
                                            [1, 4],
                                            [4, 1],
                                            [4, 4],
                                        ];
                                        const pi = positions.findIndex(
                                            ([r, c]) => r === row && c === col
                                        );
                                        if (pi >= 0 && pi < redYardTokens) yardTokenIdx = pi;
                                    }
                                    if (showBlueToken) {
                                        const positions = [
                                            [10, 1],
                                            [10, 4],
                                            [13, 1],
                                            [13, 4],
                                        ];
                                        const pi = positions.findIndex(
                                            ([r, c]) => r === row && c === col
                                        );
                                        if (pi >= 0 && pi < blueYardTokens) yardTokenIdx = pi;
                                    }

                                    return (
                                        <div
                                            key={key}
                                            className={`${styles.cell} ${styles[`yard${yardColor.charAt(0).toUpperCase() + yardColor.slice(1)}`]}`}
                                        >
                                            {(isRedYardBase ||
                                                isBlueYardBase ||
                                                isGreenYardBase ||
                                                isYellowYardBase) && (
                                                    <div className={styles.yardInner}>
                                                        {yardTokenIdx >= 0 && (
                                                            <div
                                                                className={`${styles.tokenCircle} ${yardColor === "red"
                                                                        ? styles.tokenRed
                                                                        : styles.tokenBlue
                                                                    }`}
                                                            />
                                                        )}
                                                    </div>
                                                )}
                                        </div>
                                    );
                                }

                                // Center triangle zone
                                if (cell.type === "center") {
                                    let centerClass = styles.centerDefault;
                                    // Top triangle = green
                                    if (row === 6 && col === 7) centerClass = styles.centerGreen;
                                    // Bottom triangle = yellow
                                    if (row === 8 && col === 7) centerClass = styles.centerYellow;
                                    // Left triangle = red
                                    if (row === 7 && col === 6) centerClass = styles.centerRed;
                                    // Right triangle = blue (nope, it's positioned differently)
                                    if (row === 7 && col === 8) centerClass = styles.centerBlueC;
                                    // Center-center
                                    if (row === 7 && col === 7) centerClass = styles.centerHome;

                                    return (
                                        <div
                                            key={key}
                                            className={`${styles.cell} ${centerClass}`}
                                        >
                                            {row === 7 && col === 7 && <span>🏠</span>}
                                        </div>
                                    );
                                }

                                // Track cell
                                if (cell.type === "track") {
                                    let trackClass = styles.trackCell;
                                    if (cell.safe) trackClass += ` ${styles.safeCell}`;
                                    if (cell.start === "red")
                                        trackClass += ` ${styles.startRed}`;
                                    if (cell.start === "blue")
                                        trackClass += ` ${styles.startBlue}`;
                                    if (cell.start === "green")
                                        trackClass += ` ${styles.startGreen}`;
                                    if (cell.start === "yellow")
                                        trackClass += ` ${styles.startYellow}`;

                                    return (
                                        <div key={key} className={`${styles.cell} ${trackClass}`}>
                                            {cell.safe && !tokenInfo && (
                                                <span className={styles.starIcon}>★</span>
                                            )}
                                            {tokenInfo && (
                                                <div
                                                    className={`${styles.tokenCircle} ${tokenInfo.color === "red"
                                                            ? styles.tokenRed
                                                            : styles.tokenBlue
                                                        }`}
                                                >
                                                    {tokenInfo.indices.length > 1 &&
                                                        tokenInfo.indices.length}
                                                </div>
                                            )}
                                        </div>
                                    );
                                }

                                // Home stretch
                                if (
                                    cell.type === "home-red" ||
                                    cell.type === "home-blue"
                                ) {
                                    const stretchClass =
                                        cell.type === "home-red"
                                            ? styles.homeStretchRed
                                            : styles.homeStretchBlue;

                                    return (
                                        <div
                                            key={key}
                                            className={`${styles.cell} ${stretchClass}`}
                                        >
                                            {tokenInfo && (
                                                <div
                                                    className={`${styles.tokenCircle} ${tokenInfo.color === "red"
                                                            ? styles.tokenRed
                                                            : styles.tokenBlue
                                                        }`}
                                                />
                                            )}
                                        </div>
                                    );
                                }

                                // Empty
                                return (
                                    <div key={key} className={`${styles.cell} ${styles.emptyCell}`} />
                                );
                            })
                        )}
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
