-- Ludus: Create games table
CREATE TABLE IF NOT EXISTS games (
    id UUID PRIMARY KEY,
    game_type VARCHAR(20) NOT NULL,
    duel_mode VARCHAR(20) NOT NULL,
    status VARCHAR(30) NOT NULL DEFAULT 'WaitingForPlayers',
    player_white UUID NOT NULL,
    player_black UUID,
    stake_amount BIGINT NOT NULL DEFAULT 0,
    result JSONB,
    move_history JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Indexes for common queries
CREATE INDEX IF NOT EXISTS idx_games_status ON games(status);
CREATE INDEX IF NOT EXISTS idx_games_created_at ON games(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_games_player_white ON games(player_white);
CREATE INDEX IF NOT EXISTS idx_games_player_black ON games(player_black);
