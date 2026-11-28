# Architecture decisions

## Decision 1: Rust owns application behavior

Business rules and use cases live under `crates/`. Tauri commands and Axum handlers are transport adapters only. Do not put business logic in React components, Tauri command handlers, or HTTP handlers.

## Decision 2: React is the shared presentation layer

The same Vite-built frontend is used by the Tauri shell and by a browser deployment. `src/lib/api.ts` selects a transport at runtime. UI modules must call this API boundary rather than importing Tauri APIs directly.

## Decision 3: Keep transports optional

A desktop/mobile build can work without the Axum server. A hosted web build calls the Axum service. Shared Rust use cases should not depend on Tauri, Axum, HTTP types, or browser APIs.

## Decision 4: Storage is an adapter

`starter-storage` defines an interface and a test implementation. Add a SQLite implementation behind this crate after defining data ownership, migrations, concurrency, encryption needs, and backup/retention behavior. Prefer SQLx for async SQLite access if the app's workload benefits from it; do not expose SQLx types to domain/application crates.

## Decision 5: Platform-specific code is isolated

Add macOS, Windows, Linux, iOS, and Android integrations behind `starter-platform` or platform-specific Tauri plugins. Use explicit capability permissions and test each platform independently.

## Dependency direction

`domain` <- `application` <- transport adapters (`desktop-app`, `web-server`).

`contracts` is a serialization boundary shared by adapters and the frontend schema. Infrastructure and storage are implementation details; avoid allowing them to leak into domain types.

## Future SQLite design notes

When a real data model exists, implement persistence inside `crates/storage` behind the existing `KeyValueStore`-style traits (or a new repository trait defined there):

- Use SQLx with the `sqlite` feature for async access; keep all SQLx types inside `starter-storage`.
- Define migrations as versioned SQL files embedded in the crate; run them at startup before serving traffic.
- Decide ownership per entity: single-user local DB on desktop/mobile vs. server-owned DB for web deployments. Do not share one database file across Tauri and Axum processes.
- Evaluate encryption (e.g. SQLCipher) only if the threat model requires it; it changes the build and key-management story.
- `MemoryStore` uses a synchronous `RwLock`; any async SQLite implementation must not block Tokio worker threads — use `tokio::task::spawn_blocking` or an async driver.
