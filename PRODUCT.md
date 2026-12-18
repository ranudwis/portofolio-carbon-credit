# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Portfolio visitors — recruiters, hiring managers, and engineers — evaluating this project as a demonstration of full-stack product and engineering work. Demo tenants and their users are the accounts a visitor can enter as. Assumption inferred from the brief: the login page is a portfolio entry point first and a working app gate second.

## Product Purpose

A multi-tenant carbon credit portfolio platform where each tenant can produce, hold, transfer, and retire carbon credits, with access controlled by groups and roles. The login page explains what the visitor is looking at and lets them enter the demo as a seeded tenant user. Success means a visitor understands the no-server architecture within seconds, trusts the demo, and enters the app as one of the demo users.

## Positioning

A full-stack portfolio app whose backend is Rust compiled to WebAssembly and running entirely in the browser against IndexedDB — no paid server to keep alive. The same backend logic is written to be recompiled as a conventional backend service for real production. The author builds it this way partly because they enjoy Rust.

## Operating Context

The entire app is static files plus a wasm module. All data lives in the visitor's current browser (IndexedDB), cannot sync across PCs or browsers, and resets if browser storage is cleared. Login lives only in the current browser tab. The demo is seeded on first load with two tenants and one user per tenant.

## Capabilities and Constraints

- No server, network API, or hosted database. All backend logic compiles to wasm and runs in the browser; state lives in IndexedDB.
- Backend endpoints needed by login: list tenants, list users for each tenant, and log in as a user.
- Frontend stack: Vue 3, TypeScript, Vite, Pinia, OpenVue (PrimeVue components with Aura preset), auto-imported components.
- The source repository is public at https://github.com/ranudwis/portofolio-carbon-credit and is linked from the login page.
- Demo seed data: Main Company (user "Admin of Main Company", username `admin-main-company`) and Polluting Company (user "Admin of Polluting Company", username `admin-polluting-company`).
- Login state must not persist beyond the current tab (no cross-tab or cross-session login).

## Brand Commitments

None established yet beyond the project's own naming: "Carbon credit portfolio" and the public GitHub repository.

## Evidence on Hand

- Seed data and calculation rules in `backend/src/api/seed.rs` and `backend/src/algorithm.rs`.
- Domain documentation in `README.md` and the entity diagram in `plan/entity.puml` / `plan/entity.svg`.
- Repository: https://github.com/ranudwis/portofolio-carbon-credit

## Product Principles

- Show the mechanism, don't just claim it: the login page should make the browser-resident Rust backend legible.
- Be honest about limits: local-only data and tab-only login are stated plainly, not hidden.
- The demo must work in one click: a visitor picks a seeded user and is in.
- Keep the backend portable: endpoints stay shaped like ordinary HTTP routes so the wasm crate can become a server later.

## Accessibility & Inclusion

No product-specific requirement established. Baseline: keyboard-operable login, visible focus, semantic headings and lists, readable contrast.
