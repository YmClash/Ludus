/// BotProfile — Identifies the execution tier of a WASM bot.
///
/// Standard : lightweight bots (random, minimax, etc.)
///   fuel = 1 000 000 instructions, memory capped at 2 MB
///
/// Neural   : bots using micro_neural , tract-onnx inference or nnue
///   fuel = 50 000 000 instructions, memory capped at 16 MB
///   Detected via `__LUDUS_NEURAL__` export in the WASM module.

/// Export name that signals a neural bot (set by `export_bot!` macro).
pub const NEURAL_SIGNAL: &str = "__LUDUS_NEURAL__";

/// Fuel budget for standard bots (~1M is plenty for simple search).
pub const STANDARD_FUEL: u64 = 1_000_000;

/// Fuel budget for neural bots.
/// micro_neural: ~10M per move (30 legal × 17K ops × ~20 WASM instr/op).
/// tract-onnx:   ~40M per move (larger graph).
/// 50M gives a comfortable margin for both without being unlimited.
pub const NEURAL_FUEL: u64 = 50_000_000;

pub const STANDARD_MEMORY_BYTES: usize = 2 * 1024 * 1024; //  2 MB
pub const NEURAL_MEMORY_BYTES: usize = 16 * 1024 * 1024; // 16 MB

// ─── BotProfile ──────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BotProfile {
    Standard,
    Neural,
}

impl BotProfile {
    /// Detect the profile by inspecting a compiled WASM module's exports.
    pub fn detect(module: &wasmtime::Module) -> Self {
        if module.exports().any(|e| e.name() == NEURAL_SIGNAL) {
            Self::Neural
        } else {
            Self::Standard
        }
    }

    pub fn fuel(&self) -> u64 {
        match self {
            Self::Standard => STANDARD_FUEL,
            Self::Neural => NEURAL_FUEL,
        }
    }

    pub fn max_memory_bytes(&self) -> usize {
        match self {
            Self::Standard => STANDARD_MEMORY_BYTES,
            Self::Neural => NEURAL_MEMORY_BYTES,
        }
    }

    pub fn is_neural(&self) -> bool {
        matches!(self, Self::Neural)
    }
}
