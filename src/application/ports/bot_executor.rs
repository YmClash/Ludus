/// BotExecutor port — trait for executing a bot WASM module.
/// 
/// Any implementation (WasmSandbox, mock for tests, etc.) must satisfy this.

use async_trait::async_trait;

/// Error type for bot execution failures.
#[derive(Debug, thiserror::Error)]
pub enum BotError {
    #[error("Fuel exhausted — bot took too long (> 1 000 000 instructions)")]
    FuelExhausted,

    #[error("Bot trapped (crash / unreachable): {0}")]
    Trapped(String),

    #[error("Memory limit exceeded (max 16 MB)")]
    MemoryLimit,

    #[error("WASM compile/link error: {0}")]
    CompileError(String),

    #[error("ABI error (bad pointer / invalid JSON): {0}")]
    AbiError(String),

    #[error("Execution error: {0}")]
    ExecutionError(String),
}

/// Port trait — execute a bot given its WASM bytes and a JSON game state.
/// Returns the chosen move as a JSON string (e.g. `{"from":"e2","to":"e4"}`).
#[async_trait]
pub trait BotExecutor: Send + Sync {
    async fn execute(&self, wasm_bytes: &[u8], state_json: &str) -> Result<String, BotError>;
}
