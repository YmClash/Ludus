"use client";

import { useState, useCallback, useEffect } from "react";
import { useSearchParams } from "next/navigation";
import styles from "./page.module.css";
import { usePlayerId } from "@/lib/usePlayerId";
import { useGameWebSocket, type ServerMessage } from "@/lib/useWebSocket";
import ConnectionBanner from "@/components/ConnectionBanner";
import { createGame, getGame, getUserInfo } from "@/lib/api";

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

// Parse server token data: "Yard", "T0"-"T51", "H0"-"H5", "Home"
function parseServerToken(s: string): Token {
    if (s === "Yard") return { state: "yard", position: 0 };
    if (s === "Home") return { state: "home", position: 0 };
    if (s.startsWith("T")) return { state: "track", position: parseInt(s.slice(1)) };
    if (s.startsWith("H")) return { state: "home-stretch", position: parseInt(s.slice(1)) };
    return { state: "yard", position: 0 };
}

// Parse server board data into [Player, Player]
function parseServerPlayers(board: string[][]): [Player, Player] | null {
    if (!board || board.length < 2) return null;
    const redTokens = board[0].map(parseServerToken);
    const blueTokens = board[1].map(parseServerToken);
    return [
        { color: "red", tokens: redTokens },
        { color: "blue", tokens: blueTokens },
    ];
}

// The Ludo board is a 15x15 grid.
const TRACK_CELLS: [number, number][] = [
    [5, 6], [4, 6], [3, 6], [2, 6], [1, 6], [0, 6],
    [0, 7], [0, 8],
    [1, 8], [2, 8], [3, 8], [4, 8], [5, 8],
    [6, 9], [6, 10], [6, 11], [6, 12], [6, 13], [6, 14],
    [7, 14], [8, 14],
    [8, 13], [8, 12], [8, 11], [8, 10], [8, 9],
    [9, 8], [10, 8], [11, 8], [12, 8], [13, 8], [14, 8],
    [14, 7], [14, 6],
    [13, 6], [12, 6], [11, 6], [10, 6], [9, 6],
    [8, 5], [8, 4], [8, 3], [8, 2], [8, 1], [8, 0],
    [7, 0], [6, 0],
    [6, 1], [6, 2], [6, 3], [6, 4], [6, 5],
];

const RED_HOME_STRETCH: [number, number][] = [
    [7, 1], [7, 2], [7, 3], [7, 4], [7, 5],
];
// Blue home stretch: rows 13→9, col 7 (going UP from Blue yard toward center)
const BLUE_HOME_STRETCH: [number, number][] = [
    [13, 7], [12, 7], [11, 7], [10, 7], [9, 7],
];
// Green home stretch: col 7, rows 1→5 (going DOWN from Green yard toward center)
const GREEN_HOME_STRETCH: [number, number][] = [
    [1, 7], [2, 7], [3, 7], [4, 7], [5, 7],
];
// Yellow home stretch: row 7, cols 13→9 (going LEFT from Yellow yard toward center)
const YELLOW_HOME_STRETCH: [number, number][] = [
    [7, 13], [7, 12], [7, 11], [7, 10], [7, 9],
];

const SAFE_SQUARES = new Set([0, 8, 13, 21, 26, 34, 39, 47]);
// Start positions: the safe square adjacent to each yard
const START_POSITIONS: Record<number, "red" | "blue" | "green" | "yellow"> = {
    47: "red",   // [6,1]
    8: "green",  // [1,8]
    21: "yellow", // [8,13]
    34: "blue",  // [13,6]
};

// ─── Component ───────────────────────────────────────
export default function LudoPage() {
    const searchParams = useSearchParams();
    const gameId = searchParams.get("id");
    const playerId = usePlayerId();

    const [players, setPlayers] = useState<[Player, Player]>([
        createPlayer("red"),
        createPlayer("blue"),
    ]);
    const [currentPlayer, setCurrentPlayer] = useState(0);
    const [diceValue, setDiceValue] = useState<number | null>(null);
    const [isRolling, setIsRolling] = useState(false);
    const [moveHistory, setMoveHistory] = useState<string[]>([]);
    const [message, setMessage] = useState("🔴 Rouge commence — Lancez le dé !");
    const [gameStatus, setGameStatus] = useState<string>("En attente");
    const [legalMoves, setLegalMoves] = useState<string[]>([]);
    const [isOnline, setIsOnline] = useState(false);
    const [myColor, setMyColor] = useState<number | null>(null); // 0=red, 1=blue, null=spectator
    const [redPlayerInfo, setRedPlayerInfo] = useState<{ name: string; elo: number }>({ name: "Joueur Rouge", elo: 1200 });
    const [bluePlayerInfo, setBluePlayerInfo] = useState<{ name: string; elo: number }>({ name: "Joueur Bleu", elo: 1200 });

    // Fetch player names and determine myColor
    useEffect(() => {
        if (!gameId) return;
        (async () => {
            try {
                const game = await getGame(gameId);
                // Determine which color I am
                if (playerId && game.player_white === playerId) {
                    setMyColor(0); // Red
                } else if (playerId && game.player_black === playerId) {
                    setMyColor(1); // Blue
                }
                if (game.player_white) {
                    const info = await getUserInfo(game.player_white);
                    setRedPlayerInfo({ name: info.username, elo: info.elo_rating });
                }
                if (game.player_black) {
                    const info = await getUserInfo(game.player_black);
                    setBluePlayerInfo({ name: info.username, elo: info.elo_rating });
                }
            } catch { /* names stay default */ }
        })();
    }, [gameId, playerId]);

    // WebSocket message handler
    const handleWsMessage = useCallback((msg: ServerMessage) => {
        console.log("[Ludo] WS message:", msg.type, msg);
        switch (msg.type) {
            case "GameState":
                setCurrentPlayer(msg.turn.toLowerCase() === "red" ? 0 : 1);
                setGameStatus(msg.status);
                setLegalMoves(msg.legal_moves);
                setMoveHistory(msg.move_history);
                // Sync players from server
                if (msg.board && msg.board.length >= 2) {
                    const parsed = parseServerPlayers(msg.board);
                    if (parsed) setPlayers(parsed);
                    // Parse dice from row 2
                    if (msg.board.length >= 3 && msg.board[2].length >= 2) {
                        const dice = parseInt(msg.board[2][1]);
                        setDiceValue(dice > 0 ? dice : null);
                    }
                }
                {
                    const color = msg.turn.toLowerCase() === "red" ? "🔴 Rouge" : "🔵 Bleu";
                    setMessage(`${color} — ${msg.legal_moves.length > 0 ? "Choisissez un pion" : "Lancez le dé !"}`);
                }
                break;

            case "DiceRolled":
                console.log("[Ludo] Dice rolled:", msg.value, "legal_moves:", msg.legal_moves);
                setDiceValue(msg.value);
                setLegalMoves(msg.legal_moves);
                setIsRolling(false);
                {
                    const color = currentPlayer === 0 ? "🔴 Rouge" : "🔵 Bleu";
                    if (msg.legal_moves.length === 0) {
                        setMessage(`${color} a lancé ${msg.value}. Pas de coup possible — tour suivant.`);
                        setTimeout(() => {
                            setDiceValue(null);
                            setLegalMoves([]);
                        }, 1500);
                    } else if (msg.value === 6) {
                        setMessage(`${color} a lancé 6 ! Sortez un pion ou avancez !`);
                    } else {
                        setMessage(`${color} a lancé ${msg.value}. Choisissez un pion.`);
                    }
                }
                break;

            case "MoveAccepted":
                console.log("[Ludo] Move accepted:", msg.notation);
                setDiceValue(null);
                setLegalMoves([]);
                break;

            case "MoveRejected":
                console.log("[Ludo] Move rejected:", msg.reason);
                setMessage(`❌ Coup rejeté: ${msg.reason}`);
                break;

            case "GameOver":
                setGameStatus(msg.status);
                setMessage(`🏆 Partie terminée: ${msg.status}`);
                break;

            case "Error":
                console.warn("[Ludo] WS Error:", msg.message);
                setMessage(`⚠️ ${msg.message}`);
                break;
        }
    }, [currentPlayer]);

    const { status: connStatus, connect, sendMove, sendResign, sendRollDice, reconnectAttempt, maxReconnectAttempts } = useGameWebSocket({
        gameId: gameId || "offline",
        onMessage: handleWsMessage,
        onConnect: () => {
            setIsOnline(true);
            setMessage("🟢 Connecté — Lancez le dé !");
        },
        onDisconnect: () => {
            setIsOnline(false);
            setMessage("🔴 Déconnecté");
        },
        autoReconnect: true,
    });

    // Connect to WS when we have a game ID
    useEffect(() => {
        if (gameId && playerId) {
            connect();
        }
    }, [gameId, playerId, connect]);

    // Online dice roll
    const isMyTurn = !isOnline || myColor === currentPlayer;

    const rollDice = useCallback(() => {
        if (isRolling) return;

        if (isOnline && playerId) {
            if (myColor !== currentPlayer) {
                setMessage("⏳ C'est le tour de l'adversaire !");
                return;
            }
            setIsRolling(true);
            sendRollDice(playerId);
            return;
        }

        // Offline dice roll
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
                    setMessage(`${color} a lancé ${finalValue}. Pas de pion en jeu — tour suivant.`);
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
    }, [isRolling, players, currentPlayer, isOnline, playerId, sendRollDice, myColor]);

    const handleTokenClick = useCallback(
        (tokenIndex: number) => {
            if (diceValue === null || isRolling) return;

            // Online mode: send move via WebSocket
            if (isOnline && playerId) {
                if (myColor !== currentPlayer) {
                    setMessage("⏳ C'est le tour de l'adversaire !");
                    return;
                }
                sendMove(playerId, diceValue.toString(), tokenIndex.toString());
                console.log("[Ludo] Sent move: dice=", diceValue, "token=", tokenIndex);
                return;
            }

            // Offline mode
            const newPlayers: [Player, Player] = [
                { ...players[0], tokens: [...players[0].tokens] },
                { ...players[1], tokens: [...players[1].tokens] },
            ];
            const token = { ...newPlayers[currentPlayer].tokens[tokenIndex] };
            const color = currentPlayer === 0 ? "🔴 Rouge" : "🔵 Bleu";

            if (token.state === "yard") {
                if (diceValue !== 6) return;
                token.state = "track";
                token.position = currentPlayer === 0 ? 47 : 34;
                setMessage(`${color} — Pion ${tokenIndex + 1} entre en jeu !`);
            } else if (token.state === "track") {
                token.position = (token.position + diceValue) % 52;
                setMessage(`${color} — Pion ${tokenIndex + 1} avance de ${diceValue} cases.`);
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
                setMessage(`🏆 ${color} a gagné ! Tous les pions sont à la maison !`);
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
        [diceValue, isRolling, players, currentPlayer, isOnline, playerId, sendMove, myColor]
    );

    const resetGame = () => {
        setPlayers([createPlayer("red"), createPlayer("blue")]);
        setCurrentPlayer(0);
        setDiceValue(null);
        setIsRolling(false);
        setMoveHistory([]);
        setLegalMoves([]);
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

    const redYardTokens = players[0].tokens.filter((t) => t.state === "yard").length;
    const blueYardTokens = players[1].tokens.filter((t) => t.state === "yard").length;
    const diceEmojis = ["", "⚀", "⚁", "⚂", "⚃", "⚄", "⚅"];

    function getCellType(row: number, col: number): {
        type: "yard-red" | "yard-blue" | "yard-green" | "yard-yellow" | "track" | "home-red" | "home-blue" | "home-green" | "home-yellow" | "center" | "empty";
        trackIndex?: number;
        safe?: boolean;
        start?: "red" | "blue" | "green" | "yellow";
        homeStretchIndex?: number;
        homeStretchColor?: "red" | "blue" | "green" | "yellow";
    } {
        if (row < 6 && col < 6) return { type: "yard-red" };
        if (row < 6 && col > 8) return { type: "yard-green" };
        if (row > 8 && col < 6) return { type: "yard-blue" };
        if (row > 8 && col > 8) return { type: "yard-yellow" };
        if (row >= 6 && row <= 8 && col >= 6 && col <= 8) return { type: "center" };

        for (let i = 0; i < TRACK_CELLS.length; i++) {
            if (TRACK_CELLS[i][0] === row && TRACK_CELLS[i][1] === col) {
                const safe = SAFE_SQUARES.has(i);
                const start = START_POSITIONS[i];
                return { type: "track", trackIndex: i, safe, start };
            }
        }

        for (let i = 0; i < RED_HOME_STRETCH.length; i++) {
            if (RED_HOME_STRETCH[i][0] === row && RED_HOME_STRETCH[i][1] === col)
                return { type: "home-red", homeStretchIndex: i, homeStretchColor: "red" };
        }
        for (let i = 0; i < BLUE_HOME_STRETCH.length; i++) {
            if (BLUE_HOME_STRETCH[i][0] === row && BLUE_HOME_STRETCH[i][1] === col)
                return { type: "home-blue", homeStretchIndex: i, homeStretchColor: "blue" };
        }
        for (let i = 0; i < GREEN_HOME_STRETCH.length; i++) {
            if (GREEN_HOME_STRETCH[i][0] === row && GREEN_HOME_STRETCH[i][1] === col)
                return { type: "home-green", homeStretchIndex: i, homeStretchColor: "green" };
        }
        for (let i = 0; i < YELLOW_HOME_STRETCH.length; i++) {
            if (YELLOW_HOME_STRETCH[i][0] === row && YELLOW_HOME_STRETCH[i][1] === col)
                return { type: "home-yellow", homeStretchIndex: i, homeStretchColor: "yellow" };
        }

        return { type: "empty" };
    }

    const isClickable = diceValue !== null && !isRolling;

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
                        <h1>🎲 Ludo</h1>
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

                    {/* Dice */}
                    <div className={styles.diceArea}>
                        <button
                            className={`${styles.diceBtn} ${isRolling ? styles.diceRolling : ""}`}
                            onClick={rollDice}
                            disabled={diceValue !== null || isRolling || (isOnline && !isMyTurn)}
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
                    <div className={`${styles.playerCard} ${styles.redCard}`}>
                        <div className={styles.playerHead}>
                            <span className={styles.playerName}>🔴 {redPlayerInfo.name}</span>
                            {currentPlayer === 0 && <div className={styles.turnDot} />}
                        </div>
                        <div className={styles.tokenRow}>
                            {players[0].tokens.map((token, ti) => (
                                <button
                                    key={ti}
                                    className={`${styles.yardToken} ${styles.redToken} ${isClickable && currentPlayer === 0 && isMyTurn ? styles.clickable : ""}`}
                                    onClick={() => currentPlayer === 0 && isMyTurn && handleTokenClick(ti)}
                                    disabled={!isClickable || currentPlayer !== 0 || !isMyTurn}
                                >
                                    {token.state === "yard" ? "🏠" : token.state === "home" ? "🏆" : `T${token.position}`}
                                </button>
                            ))}
                        </div>
                    </div>

                    <div className={`${styles.playerCard} ${styles.blueCard}`}>
                        <div className={styles.playerHead}>
                            <span className={styles.playerName}>🔵 {bluePlayerInfo.name}</span>
                            {currentPlayer === 1 && <div className={styles.turnDot} />}
                        </div>
                        <div className={styles.tokenRow}>
                            {players[1].tokens.map((token, ti) => (
                                <button
                                    key={ti}
                                    className={`${styles.yardToken} ${styles.blueTokenBtn} ${isClickable && currentPlayer === 1 && isMyTurn ? styles.clickable : ""}`}
                                    onClick={() => currentPlayer === 1 && isMyTurn && handleTokenClick(ti)}
                                    disabled={!isClickable || currentPlayer !== 1 || !isMyTurn}
                                >
                                    {token.state === "yard" ? "🏠" : token.state === "home" ? "🏆" : `T${token.position}`}
                                </button>
                            ))}
                        </div>
                    </div>

                    <div className={styles.controls}>
                        {!gameId ? (
                            <button
                                className="btn btn-primary"
                                onClick={async () => {
                                    if (!playerId) return;
                                    try {
                                        const res = await createGame({
                                            game_type: "Ludo",
                                            duel_mode: "HumanVsHuman",
                                            player_id: playerId,
                                            stake_amount: 50,
                                        });
                                        window.location.href = `/games/ludo?id=${res.game_id}`;
                                    } catch (e) {
                                        setMessage(`⚠️ ${e instanceof Error ? e.message : "Erreur"}`);
                                    }
                                }}
                                style={{ width: "100%" }}
                            >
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
                        {Array.from({ length: 15 }, (_, row) =>
                            Array.from({ length: 15 }, (_, col) => {
                                const cell = getCellType(row, col);
                                const key = `${row}-${col}`;
                                const tokenInfo = tokenMap.get(key);

                                if (cell.type.startsWith("yard-")) {
                                    const yardColor = cell.type.replace("yard-", "");
                                    const isRedYardBase = yardColor === "red" && row >= 1 && row <= 4 && col >= 1 && col <= 4;
                                    const isBlueYardBase = yardColor === "blue" && row >= 10 && row <= 13 && col >= 1 && col <= 4;
                                    const isGreenYardBase = yardColor === "green" && row >= 1 && row <= 4 && col >= 10 && col <= 13;
                                    const isYellowYardBase = yardColor === "yellow" && row >= 10 && row <= 13 && col >= 10 && col <= 13;

                                    const showRedToken = yardColor === "red" && ((row === 1 && col === 1) || (row === 1 && col === 4) || (row === 4 && col === 1) || (row === 4 && col === 4));
                                    const showBlueToken = yardColor === "blue" && ((row === 10 && col === 1) || (row === 10 && col === 4) || (row === 13 && col === 1) || (row === 13 && col === 4));

                                    let yardTokenIdx = -1;
                                    if (showRedToken) {
                                        const positions = [[1, 1], [1, 4], [4, 1], [4, 4]];
                                        const pi = positions.findIndex(([r, c]) => r === row && c === col);
                                        if (pi >= 0 && pi < redYardTokens) yardTokenIdx = pi;
                                    }
                                    if (showBlueToken) {
                                        const positions = [[10, 1], [10, 4], [13, 1], [13, 4]];
                                        const pi = positions.findIndex(([r, c]) => r === row && c === col);
                                        if (pi >= 0 && pi < blueYardTokens) yardTokenIdx = pi;
                                    }

                                    return (
                                        <div key={key} className={`${styles.cell} ${styles[`yard${yardColor.charAt(0).toUpperCase() + yardColor.slice(1)}`]}`}>
                                            {(isRedYardBase || isBlueYardBase || isGreenYardBase || isYellowYardBase) && (
                                                <div className={styles.yardInner}>
                                                    {yardTokenIdx >= 0 && (
                                                        <div className={`${styles.tokenCircle} ${yardColor === "red" ? styles.tokenRed : styles.tokenBlue}`} />
                                                    )}
                                                </div>
                                            )}
                                        </div>
                                    );
                                }

                                if (cell.type === "center") {
                                    let centerClass = styles.centerDefault;
                                    if (row === 6 && col === 7) centerClass = styles.centerGreen;
                                    if (row === 8 && col === 7) centerClass = styles.centerBlueC;
                                    if (row === 7 && col === 6) centerClass = styles.centerRed;
                                    if (row === 7 && col === 8) centerClass = styles.centerYellow;
                                    if (row === 7 && col === 7) centerClass = styles.centerHome;
                                    return (
                                        <div key={key} className={`${styles.cell} ${centerClass}`}>
                                            {row === 7 && col === 7 && <span>🏠</span>}
                                        </div>
                                    );
                                }

                                if (cell.type === "track") {
                                    let trackClass = styles.trackCell;
                                    if (cell.safe) trackClass += ` ${styles.safeCell}`;
                                    if (cell.start === "red") trackClass += ` ${styles.startRed}`;
                                    if (cell.start === "blue") trackClass += ` ${styles.startBlue}`;
                                    if (cell.start === "green") trackClass += ` ${styles.startGreen}`;
                                    if (cell.start === "yellow") trackClass += ` ${styles.startYellow}`;
                                    return (
                                        <div key={key} className={`${styles.cell} ${trackClass}`}>
                                            {cell.safe && !tokenInfo && <span className={styles.starIcon}>★</span>}
                                            {tokenInfo && (
                                                <div className={`${styles.tokenCircle} ${tokenInfo.color === "red" ? styles.tokenRed : styles.tokenBlue}`}>
                                                    {tokenInfo.indices.length > 1 && tokenInfo.indices.length}
                                                </div>
                                            )}
                                        </div>
                                    );
                                }

                                if (cell.type === "home-red" || cell.type === "home-blue" || cell.type === "home-green" || cell.type === "home-yellow") {
                                    const stretchClasses: Record<string, string> = {
                                        "home-red": styles.homeStretchRed,
                                        "home-blue": styles.homeStretchBlue,
                                        "home-green": styles.homeStretchGreen,
                                        "home-yellow": styles.homeStretchYellow,
                                    };
                                    const stretchClass = stretchClasses[cell.type] || "";
                                    return (
                                        <div key={key} className={`${styles.cell} ${stretchClass}`}>
                                            {tokenInfo && (
                                                <div className={`${styles.tokenCircle} ${tokenInfo.color === "red" ? styles.tokenRed : styles.tokenBlue}`} />
                                            )}
                                        </div>
                                    );
                                }

                                return <div key={key} className={`${styles.cell} ${styles.emptyCell}`} />;
                            })
                        )}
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
