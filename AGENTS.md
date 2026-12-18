# AGENTS.md

Instructions for working in this repo.

## Layout

- `frontend/` — Vue 3 + TypeScript + Vite SPA. Self-contained pnpm package; run every `pnpm` command from here.
- `backend/` — Rust, compiled to WebAssembly with `wasm-pack`. Not a service: it simulates the API in the browser and persists to IndexedDB.
- `plan/` — PlantUML sources and exported SVGs. `plan/entity.puml` is the schema source of truth.
- Root — repo-wide docs only (`README.md`, this file). No root `package.json`.

## Hard constraints

- No server, network API, or hosted database. All backend logic compiles to wasm and runs in the browser; state lives in IndexedDB.
- Use pnpm only; `frontend/pnpm-lock.yaml` is the lockfile.
- Wasm output is generated into `frontend/src/backend/pkg` and is gitignored. Never edit it by hand or copy it there.
- Keep `backend/src/entity/` in sync with `plan/entity.puml`; after editing the diagram run `plantuml plan/entity.puml` and keep `plan/entity.svg` updated.

## Build order

`pnpm run build` does not build the wasm. Once frontend code imports `@/backend/pkg/backend`:

```bash
cd frontend
pnpm run build:wasm   # wasm-pack build ../backend --out-dir ../frontend/src/backend/pkg
pnpm run type-check
```

`type-check` and `build` read `pkg/` from disk, so a stale package silently yields old types (a missing one breaks module resolution). `pnpm run watch:wasm` rebuilds on change.

## Validate

Frontend (from `frontend/`):

- `pnpm run type-check`, `pnpm run lint`, `pnpm run build`, `pnpm run test:unit`.
- `pnpm run lint` runs `oxlint --fix` then `eslint --fix`: it rewrites files and does not check formatting. Use `pnpm run format` (Prettier: no semicolons, single quotes, 100 cols).
- `pnpm run test:e2e` (Playwright) starts its own server: dev on `:5173`, or `preview` on `:4173` when `CI` is set.
- `pnpm run deploy` builds wasm + frontend locally, then uploads `dist/` to Cloudflare Workers Static Assets with `wrangler deploy` (config in `frontend/wrangler.toml`). `pnpm run cf:dev` previews it under workerd.

Backend (from `backend/`):

- `cargo check --target wasm32-unknown-unknown` for fast feedback.
- `wasm-pack test --headless --chrome` runs `backend/tests/web.rs`, which asserts the schema (all `entity::ALL` stores exist, upgrades add missing ones). A browser flag is required (`--chrome` / `--firefox` / `--node`); `wasm-pack test --headless` alone errors out.
- `cargo test` compiles and exits green after running 0 tests (`tests/web.rs` is `cfg(target_arch = "wasm32")`). Never cite it as verification.
- Duplicate `#[wasm_bindgen]` symbols surface at build/bindgen time, not in `cargo check`; only `pnpm run build:wasm` validates the JS glue and the generated `.d.ts`.

## Backend conventions

- `db::connection()` returns a cached `Database` via `thread_local` (the handle is `!Send`). Call it inside each endpoint; it clones the handle, so never hold the `RefCell` borrow across an `.await`.
- Transactions roll back unless you `tx.commit().await?` — write endpoints must commit.
- Schema changes: add the module, register it in `entity::ALL`, and bump `DB_VERSION`. `db::upgrade` recreates whatever is missing, so no per-version block is needed. Indexes are created with their store — adding or changing an index on an existing store needs a manual migration, since this crate does not expose the `versionchange` transaction.
- One file per entity exporting `STORE`, `Model`, `Column`, `Relation`; the module name matches its table in `entity.puml`.
- Every row struct is named `Model`, so `#[wasm_bindgen(getter_with_clone, js_name = User)]` is mandatory — without `js_name`, generated symbols collide at link time. `getter_with_clone` is required for any non-`Copy` `pub` field; it clones on each property read.
- Field mapping: tuples are rejected at the boundary (use a struct like `GeoPoint`), `Vec<u8>` becomes `Uint8Array`, and fields with no JS representation need `#[wasm_bindgen(skip)]` (serde still persists them).
- Endpoints: `#[wasm_bindgen(js_name = getUser)] pub async fn get_user(..) -> Result<T, JsValue>` produces a camelCase export that resolves or rejects a Promise. Use `error::api_error(status, msg)` for HTTP-shaped rejections.
- Seed endpoint: `backend/src/api/seed.rs` exports `seed()` (JS name `seed`). It builds all demo rows in memory and writes them in one read/write IndexedDB transaction. It is idempotent: it returns early if tenant `tenant-main` already exists.
  - Before editing seed rows, remember an existing browser DB will not reseed; clear/delete the `carbon` IndexedDB database (or use a fresh browser profile) to see changes. The wasm test DB is fresh per test run.
  - All seed timestamps are hardcoded local +07:00 constants at the top of `seed.rs` (`NOW = 2026-12-17T17:50:00+07:00`, previous month, report/transfer times); do not use `Date::now()`.
  - Random subareas/volumes use a fixed-seed LCG in `seed.rs`, so output is deterministic. Geometry/area matching and report math live in `backend/src/algorithm.rs` (`DummySum`: volume × 0.5 × 3.67).
  - Seed data includes 3 lower-volume revisions of A areas for the previous month to exercise overcredit correction in report 2; report 2 issuance = normal month-over-month difference + correction for old effective-date data, and every `issuance_project_component` is `is_issued = true`, has its own source account, and links to a source → holding transaction whose lines reference `account_project_component` rows.
  - Transfer transaction moves 60% of Main Company's holding balance per project component to Polluting Company's holding account, with one `transaction_project_component` line per component inside a single `transaction`.
  - `resetDatabase` exports the `POST /reset` endpoint: deletes the `carbon` IndexedDB database, clears the cached connection, reopens it, and re-seeds.
  - Browser seed assertions live in `backend/tests/web.rs` (`seed_populates_demo_data_and_adjustments`); keep counts/amount expectations in sync when changing seed rows.
  - `frontend/src/main.ts` awaits `seed()` during bootstrap on first load. After editing backend seed code, rerun `pnpm run build:wasm`; the frontend imports the generated `@/backend/pkg/backend`.

## Frontend conventions

- `@` maps to `frontend/src`.
- Components are auto-imported by `unplugin-vue-components` with `PrimeVueResolver` from `@openvue/auto-import-resolver`: use `<Button />` etc. directly, never register globally. `src/components.d.ts` is generated — don't hand-edit it, and keep it tracked so a fresh clone type-checks.
- SFCs use `<script setup lang="ts">`; Pinia setup stores live in `src/stores`; routes in `src/router/index.ts` (currently empty). Theme/plugin wiring is in `src/main.ts` (`OpenVue` + Aura preset).

## Git

- If you (an AI/LLM agent) are the one making a commit, prefix the commit message with `LLM: `.

## Gotchas

- `backend/.gitignore` ignores `Cargo.lock` (wasm-pack template default), so it will not be committed unless that rule is changed.
