/**
 * 🏛️ Ludus API Client
 * Connects the Next.js frontend to the Rust backend REST API.
 */

const API_URL = process.env.NEXT_PUBLIC_API_URL || "http://localhost:3000";

// ─── Types ───────────────────────────────────────────

export interface CreateGameRequest {
    game_type: "Chess" | "Checkers" | "Ludo";
    duel_mode: "HumanVsHuman" | "BotVsBot" | "HumanVsBot";
    player_id: string;
    stake_amount: number;
}

export interface CreateGameResponse {
    game_id: string;
    message: string;
}

export interface GameMetadata {
    id: string;
    game_type: string;
    duel_mode: string;
    player_white: string;
    player_black: string | null;
    stake: { amount: number };
    status: string;
    created_at: string;
}

export interface MakeMoveRequest {
    player_id: string;
    from: string;
    to: string;
    promotion?: string;
}

export interface MoveResponse {
    notation: string;
    status: string;
}

export interface JoinGameRequest {
    player_id: string;
}

export interface ResignRequest {
    player_id: string;
}

export interface GameEngineState {
    board: unknown;
    turn: string;
    status: string;
    legal_moves: string[];
    move_history: string[];
}

export interface ErrorResponse {
    error: string;
}

// ─── API Functions ───────────────────────────────────

async function request<T>(
    path: string,
    options?: RequestInit
): Promise<T> {
    const res = await fetch(`${API_URL}${path}`, {
        ...options,
        headers: {
            "Content-Type": "application/json",
            ...options?.headers,
        },
    });

    if (!res.ok) {
        const error: ErrorResponse = await res.json().catch(() => ({
            error: `HTTP ${res.status}: ${res.statusText}`,
        }));
        throw new Error(error.error);
    }

    return res.json();
}

/** Health check */
export async function healthCheck(): Promise<string> {
    const res = await fetch(`${API_URL}/health`);
    return res.text();
}

/** Create a new game */
export async function createGame(
    data: CreateGameRequest
): Promise<CreateGameResponse> {
    return request<CreateGameResponse>("/api/games", {
        method: "POST",
        body: JSON.stringify(data),
    });
}

/** List recent games */
export async function listGames(): Promise<GameMetadata[]> {
    return request<GameMetadata[]>("/api/games");
}

/** Get a specific game */
export async function getGame(gameId: string): Promise<GameMetadata> {
    return request<GameMetadata>(`/api/games/${gameId}`);
}

/** Join an existing game */
export async function joinGame(
    gameId: string,
    data: JoinGameRequest
): Promise<unknown> {
    return request(`/api/games/${gameId}/join`, {
        method: "POST",
        body: JSON.stringify(data),
    });
}

/** Make a move */
export async function makeMove(
    gameId: string,
    data: MakeMoveRequest
): Promise<MoveResponse> {
    return request<MoveResponse>(`/api/games/${gameId}/moves`, {
        method: "POST",
        body: JSON.stringify(data),
    });
}

/** Resign from a game */
export async function resignGame(
    gameId: string,
    data: ResignRequest
): Promise<unknown> {
    return request(`/api/games/${gameId}/resign`, {
        method: "POST",
        body: JSON.stringify(data),
    });
}

/** Get the live game engine state (board, legal moves) */
export async function getGameState(
    gameId: string
): Promise<GameEngineState> {
    return request<GameEngineState>(`/api/games/${gameId}/state`);
}

// ─── Auth Types ──────────────────────────────────────

export interface SignupRequest {
    username: string;
    password: string;
}

export interface LoginRequest {
    username: string;
    password: string;
}

export interface AuthResponse {
    token: string;
    player_id: string;
    username: string;
    elo_rating: number;
}

export interface ProfileResponse {
    id: string;
    username: string;
    elo_rating: number;
    games_played: number;
    games_won: number;
    games_lost: number;
    games_drawn: number;
    win_rate: number;
}

// ─── Auth API Functions ──────────────────────────────

/** Sign up a new account */
export async function signup(data: SignupRequest): Promise<AuthResponse> {
    return request<AuthResponse>("/api/auth/signup", {
        method: "POST",
        body: JSON.stringify(data),
    });
}

/** Log in to existing account */
export async function login(data: LoginRequest): Promise<AuthResponse> {
    return request<AuthResponse>("/api/auth/login", {
        method: "POST",
        body: JSON.stringify(data),
    });
}

/** Get current user profile (requires JWT) */
export async function getProfile(token: string): Promise<ProfileResponse> {
    return request<ProfileResponse>("/api/auth/me", {
        headers: { Authorization: `Bearer ${token}` },
    });
}

/** Get leaderboard (top players by ELO) */
export async function getLeaderboard(): Promise<ProfileResponse[]> {
    return request<ProfileResponse[]>("/api/leaderboard");
}

/** Get public user info (name, ELO) */
export async function getUserInfo(userId: string): Promise<{ id: string; username: string; elo_rating: number }> {
    return request(`/api/users/${userId}`);
}
