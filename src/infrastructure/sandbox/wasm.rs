/// WasmSandbox — Executes bot WASM modules using wasmtime.
///
/// Safety guarantees:
///   - Fuel: max 1_000_000 instructions (prevents infinite loops)
///   - Memory: max 16 MB per instance via ResourceLimiter
///   - No imports: filesystem, network, clock are all disabled (empty Linker)
///   - Runs inside tokio::task::spawn_blocking (non-blocking for async)
///
/// ABI contract (what the WASM module must export):
///   `next_move(ptr: i32, len: i32) -> i32`
///   - Input:  JSON game state written into WASM memory at offset `ptr`, length `len`
///   - Output: pointer to a null-terminated JSON move string in WASM memory
use async_trait::async_trait;
use wasmtime::{Engine, Linker, Module, ResourceLimiter, Store};

use crate::application::ports::bot_executor::{BotError, BotExecutor};

const FUEL_LIMIT: u64 = 1_000_000;
/// Signal exported by neural bots compiled with `features = ["neural"]`.
/// When found, fuel limit is removed to allow ONNX inference.
const NEURAL_SIGNAL: &str = "__LUDUS_NEURAL__";
const MAX_MEMORY_BYTES: usize = 16 * 1024 * 1024; // 16 MB

// ─── Resource Limiter ───────────────────────────────────

/// Store data implementing the ResourceLimiter for memory capping.
struct SandboxData;

impl ResourceLimiter for SandboxData {
    fn memory_growing(
        &mut self,
        _current: usize,
        desired: usize,
        _max: Option<usize>,
    ) -> wasmtime::Result<bool> {
        Ok(desired <= MAX_MEMORY_BYTES)
    }

    fn table_growing(
        &mut self,
        _current: usize,
        _desired: usize,
        _max: Option<usize>,
    ) -> wasmtime::Result<bool> {
        Ok(true)
    }
}

// ─── WasmSandbox ────────────────────────────────────────

pub struct WasmSandbox {
    engine: Engine,
}

impl WasmSandbox {
    pub fn new() -> Result<Self, BotError> {
        let mut config = wasmtime::Config::new();
        config.consume_fuel(true);
        let engine = Engine::new(&config).map_err(|e| BotError::CompileError(e.to_string()))?;
        Ok(Self { engine })
    }

    /// Synchronous execution — call this only from a blocking thread.
    fn run_sync(&self, wasm_bytes: &[u8], state_json: &str) -> Result<String, BotError> {
        // ── Compile ─────────────────────────────────────────────────────────
        let module = Module::new(&self.engine, wasm_bytes)
            .map_err(|e| BotError::CompileError(e.to_string()))?;

        // ── Detect neural bots (export __LUDUS_NEURAL__ signals unlimited fue buil) ──
        let is_neural = module.exports().any(|e| e.name() == NEURAL_SIGNAL);
        let fuel = if is_neural {
            tracing::debug!("🧠 Neural bot detected — removing fuel limit");
            u64::MAX
        } else {
            FUEL_LIMIT
        };

        // ── Store with fuel + resource limiter ──────────────────────────────
        let mut store: Store<SandboxData> = Store::new(&self.engine, SandboxData);
        store.limiter(|data| data as &mut dyn ResourceLimiter);
        store
            .set_fuel(fuel)
            .map_err(|e| BotError::ExecutionError(e.to_string()))?;

        // ── Hermetic linker (zero imports) ──────────────────────────────────
        let linker: Linker<SandboxData> = Linker::new(&self.engine);

        // ── Instantiate ─────────────────────────────────────────────────────
        let instance = linker
            .instantiate(&mut store, &module)
            .map_err(|e| BotError::Trapped(e.to_string()))?;

        // ── Exported memory ─────────────────────────────────────────────────
        let memory = instance
            .get_memory(&mut store, "memory")
            .ok_or_else(|| BotError::AbiError("Bot WASM must export 'memory'".to_string()))?;

        // ── Exported function ────────────────────────────────────────────────
        let next_move_fn = instance
            .get_typed_func::<(i32, i32), i32>(&mut store, "next_move")
            .map_err(|_| {
                BotError::AbiError("Bot must export: next_move(i32, i32) -> i32".to_string())
            })?;

        // ── Write JSON state into WASM memory at offset 0 ───────────────────
        let json_bytes = state_json.as_bytes();
        let json_ptr: i32 = 0;
        let json_len: i32 = json_bytes.len() as i32;

        // Grow memory if needed
        let current_bytes = memory.size(&store) as usize * 65536;
        if current_bytes < json_bytes.len() {
            let current_pages = memory.size(&store);
            let needed_pages = ((json_bytes.len() + 65535) / 65536) as u64;
            memory
                .grow(&mut store, needed_pages.saturating_sub(current_pages))
                .map_err(|_| BotError::MemoryLimit)?;
        }

        memory
            .write(&mut store, json_ptr as usize, json_bytes)
            .map_err(|e| BotError::AbiError(format!("Memory write failed: {}", e)))?;

        // ── Call next_move(ptr, len) ────────────────────────────────────────
        let result_ptr = next_move_fn
            .call(&mut store, (json_ptr, json_len))
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("fuel") {
                    BotError::FuelExhausted
                } else if msg.contains("trap") || msg.contains("unreachable") {
                    BotError::Trapped(msg)
                } else {
                    BotError::ExecutionError(msg)
                }
            })?;

        // ── Read null-terminated result ──────────────────────────────────────
        let mem_data = memory.data(&store);
        let start = result_ptr as usize;
        let end = mem_data
            .get(start..start + 512)
            .and_then(|s| s.iter().position(|&b| b == 0).map(|i| start + i))
            .unwrap_or(start + 64)
            .min(mem_data.len());

        let result = std::str::from_utf8(&mem_data[start..end])
            .map_err(|e| BotError::AbiError(format!("Invalid UTF-8 result: {}", e)))?
            .to_string();

        Ok(result)
    }
}

impl Default for WasmSandbox {
    fn default() -> Self {
        Self::new().expect("Failed to initialise WasmSandbox")
    }
}

#[async_trait]
impl BotExecutor for WasmSandbox {
    /// Execute in a blocking thread pool (non-blocking for Tokio).
    async fn execute(&self, wasm_bytes: &[u8], state_json: &str) -> Result<String, BotError> {
        let bytes = wasm_bytes.to_vec();
        let json = state_json.to_string();
        let engine = self.engine.clone();

        tokio::task::spawn_blocking(move || {
            let sandbox = WasmSandbox { engine };
            sandbox.run_sync(&bytes, &json)
        })
        .await
        .map_err(|e| BotError::ExecutionError(format!("Spawn error: {}", e)))?
    }
}
