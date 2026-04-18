# Architecture — Ludus WASM Sandbox

## Vue d'ensemble

```mermaid
graph TD
    WS["ws/handler.rs\ntry_bot_move()"]
    AS["AppState\norchestrator: MatchOrchestrator\nbot_executor: WasmSandbox fallback"]
    MO["MatchOrchestrator\norchestrator.rs"]
    
    WS -->|"execute_for_session\ngame_id, player_id,\nwasm_bytes, state_json"| MO
    MO --- AS

    subgraph Orchestrator["MatchOrchestrator — orchestrator.rs"]
        direction TB

        FP["fingerprint\nlen XOR first/last 8 bytes"]
        
        subgraph Cache["ModuleCache\nHashMap&lt;u64 → Arc&lt;CachedModule&gt;&gt;"]
            CM["CachedModule\n• module: Arc&lt;Module&gt;\n• profile: BotProfile"]
        end

        subgraph Sessions["SessionStore\nHashMap&lt;SessionKey → Arc&lt;Mutex&lt;WarmSession&gt;&gt;&gt;"]
            WS2["WarmSession\n• store: Store&lt;SandboxData&gt;\n• instance: Instance\n• profile: BotProfile\n• last_used: Instant"]
        end

        FP -->|"cache HIT ✅\n0ms"| CM
        FP -->|"cache MISS ❌\nModule::new ~200ms"| COMPILE["wasmtime::Module::new\nJIT compilation"]
        COMPILE --> DETECT["BotProfile::detect\n__LUDUS_NEURAL__ export?"]
        DETECT --> CM

        CM -->|"session HIT ✅\nreuse"| WS2
        CM -->|"session MISS ❌\nWarmSession::new"| INST["Linker::instantiate\nStore création"]
        INST --> WS2
    end

    WS2 -->|"call_next_move\nstate_json"| EXEC["Exécution WASM\nnext_move ptr len → ptr"]
    EXEC --> RESULT["String résultat\ncoord UCI ex: e2e4"]
    RESULT --> WS
```

## BotProfile — config.rs

```mermaid
graph LR
    MOD["Module compilé\nwasmtime::Module"]
    DET["BotProfile::detect"]
    MOD --> DET

    DET -->|"export __LUDUS_NEURAL__ présent"| NE["Neural\nfuel = 50 000 000\nmémory = 16 MB"]
    DET -->|"absent"| ST["Standard\nfuel = 1 000 000\nmémory = 2 MB"]

    NE --> SD["SandboxData\nResourceLimiter"]
    ST --> SD
```

## Cycle de vie d'une session (BotVsBot)

```mermaid
sequenceDiagram
    participant H  as ws/handler
    participant O  as MatchOrchestrator
    participant MC as ModuleCache
    participant SS as SessionStore
    participant WM as WasmTime WASM

    Note over H,WM: 🟡 Coup 1 — Première fois

    H->>O: execute_for_session(game1, botA, bytes, state)
    O->>MC: get(fingerprint)
    MC-->>O: MISS ❌
    O->>WM: Module::new() ~200ms JIT
    O->>MC: insert(fingerprint, CachedModule)
    O->>SS: get(game1, botA)
    SS-->>O: MISS ❌
    O->>WM: Linker::instantiate → WarmSession
    O->>SS: insert(game1, botA, WarmSession)
    O->>WM: call_next_move(state_json)
    WM-->>O: "e2e4"
    O-->>H: "e2e4"

    Note over H,WM: 🟢 Coup 2+ — Session chaude

    H->>O: execute_for_session(game1, botA, bytes, state)
    O->>MC: get(fingerprint)
    MC-->>O: HIT ✅ 0ms
    O->>SS: get(game1, botA)
    SS-->>O: HIT ✅ WarmSession
    Note over WM: static mut MODEL déjà initialisé !
    O->>WM: call_next_move(state_json) ~1ms
    WM-->>O: "d7d5"
    O-->>H: "d7d5"

    Note over H,WM: 🔴 Fin de partie

    H->>O: cleanup_game(game1)
    O->>SS: retain — supprime toutes sessions de game1
```

## Comparaison avant / après

| Scénario | Avant | Après |
|---|---|---|
| 1er coup (compilation) | ~200ms | ~200ms |
| 2ème coup (même bot) | **~200ms** recompile | **0ms** cache hit |
| Init modèle NNUE/MLP | **~100ms** chaque coup | **0ms** session chaude |
| Latence totale (2ème coup) | ~300ms | **< 10ms** |
| Mémoire sessions inactives | — | Eviction TTL 30min |
