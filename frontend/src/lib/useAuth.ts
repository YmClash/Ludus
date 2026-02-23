"use client";

import { useState, useEffect, useCallback } from "react";
import { login, signup, getProfile, AuthResponse, ProfileResponse } from "./api";

const TOKEN_KEY = "ludus_token";
const USER_KEY = "ludus_user";

export interface AuthUser {
    token: string;
    player_id: string;
    username: string;
    elo_rating: number;
}

/**
 * useAuth — persists JWT in localStorage, provides login/signup/logout.
 */
export function useAuth() {
    const [user, setUser] = useState<AuthUser | null>(null);
    const [loading, setLoading] = useState(true);

    // Restore session from localStorage on mount
    useEffect(() => {
        try {
            const saved = localStorage.getItem(USER_KEY);
            if (saved) {
                const parsed = JSON.parse(saved) as AuthUser;
                setUser(parsed);
            }
        } catch {
            // Invalid stored data
        }
        setLoading(false);
    }, []);

    const persistUser = useCallback((auth: AuthResponse) => {
        const u: AuthUser = {
            token: auth.token,
            player_id: auth.player_id,
            username: auth.username,
            elo_rating: auth.elo_rating,
        };
        localStorage.setItem(TOKEN_KEY, auth.token);
        localStorage.setItem(USER_KEY, JSON.stringify(u));
        setUser(u);
        return u;
    }, []);

    const doLogin = useCallback(
        async (username: string, password: string) => {
            const res = await login({ username, password });
            return persistUser(res);
        },
        [persistUser]
    );

    const doSignup = useCallback(
        async (username: string, password: string) => {
            const res = await signup({ username, password });
            return persistUser(res);
        },
        [persistUser]
    );

    const doLogout = useCallback(() => {
        localStorage.removeItem(TOKEN_KEY);
        localStorage.removeItem(USER_KEY);
        setUser(null);
    }, []);

    const fetchProfile = useCallback(async (): Promise<ProfileResponse | null> => {
        if (!user?.token) return null;
        try {
            return await getProfile(user.token);
        } catch {
            return null;
        }
    }, [user?.token]);

    return {
        user,
        loading,
        isAuthenticated: !!user,
        login: doLogin,
        signup: doSignup,
        logout: doLogout,
        fetchProfile,
    };
}
