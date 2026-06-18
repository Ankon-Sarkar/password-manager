# AGENTS.md

This file provides guidance for AI agents working in this repository.

---

## Project Overview

Password Vault is a secure, minimalist desktop password manager built with Tauri v2. It stores user credentials in a fully encrypted SQLite vault, protected by a master password using Argon2id key derivation and AES-256-GCM authenticated encryption. The application provides registration, login, and a clean vault interface for managing passwords with search, generation, and auto-lock capabilities.

**MVP Goal:** Functional desktop password manager where a user can register, log in, store/retrieve/search passwords, generate strong passwords, and rely on automatic lock protection.

---

## Tech Stack

| Technology | Usage |
|---|---|
| **Tauri v2** | Desktop application framework (Rust backend + webview frontend) |
| **Rust** | Backend: crypto, vault management, SQLite, clipboard, IPC commands |
| **React 18** | Frontend UI library |
| **TypeScript 5.x** | Frontend language (strict mode) |
| **Vite 6.x** | Build tool and dev server |
| **Tailwind CSS 4.x** | Styling (utility-first, dark/light theme) |
| **react-router-dom 7.x** | Client-side routing |
| **Zustand 5.x** | State management (auth store, vault store) |
| **lucide-react** | Icon library |
| **rusqlite** | SQLite database engine (Rust, bundled feature) |
| **argon2** | Argon2id key derivation (Rust) |
| **aes-gcm** | AES-256-GCM authenticated encryption (Rust) |
| **serde / serde_json** | JSON serialization for IPC (Rust) |
| **thiserror** | Error type definitions (Rust) |
| **uuid** | Entry ID generation (Rust) |
| **chrono** | Timestamp generation (Rust) |

---

## Commands

```bash
# Development — start Tauri dev server with HMR
npm run tauri dev

# Build for production
npm run tauri build

# Run Rust tests only
cargo test

# TypeScript type-check
npx tsc --noEmit

# Lint frontend
npm run lint

# Format Rust code
cargo fmt

# Lint Rust code
cargo clippy -- -D warnings
```

---

## Project Structure

```
password-vault/
├── .github/workflows/
│   ├── ci.yml
│   └── release.yml
├── src-tauri/                     # Rust backend
│   ├── src/
│   │   ├── main.rs                # Tauri entry point
│   │   ├── lib.rs                 # Module re-exports
│   │   ├── commands/
│   │   │   ├── mod.rs
│   │   │   ├── auth.rs            # register, login, lock
│   │   │   └── vault.rs           # CRUD + generate_password
│   │   ├── crypto/
│   │   │   ├── mod.rs
│   │   │   ├── hash.rs            # Argon2id (auth + key derivation)
│   │   │   └── cipher.rs          # AES-256-GCM
│   │   ├── db/
│   │   │   ├── mod.rs
│   │   │   ├── connection.rs      # rusqlite in-memory management
│   │   │   └── migrations.rs      # Schema versioning
│   │   ├── vault/
│   │   │   ├── mod.rs
│   │   │   ├── encryptor.rs       # Read/decrypt + encrypt/write vault file
│   │   │   └── models.rs          # VaultEntry, VaultMeta structs
│   │   └── error.rs               # Unified error types (thiserror)
│   ├── tests/
│   │   ├── crypto_test.rs
│   │   └── vault_test.rs
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── capabilities/default.json
│   └── icons/
├── src/                           # React frontend
│   ├── components/
│   │   ├── ui/                    # Primitives
│   │   │   ├── Button.tsx
│   │   │   ├── Input.tsx
│   │   │   ├── Dialog.tsx
│   │   │   └── Card.tsx
│   │   ├── layout/
│   │   │   ├── AppShell.tsx
│   │   │   └── Header.tsx
│   │   └── features/
│   │       ├── auth/
│   │       │   ├── LoginForm.tsx
│   │       │   └── RegisterForm.tsx
│   │       └── vault/
│   │           ├── EntryList.tsx
│   │           ├── EntryCard.tsx
│   │           └── EntryForm.tsx
│   ├── hooks/
│   │   ├── useAuth.ts
│   │   ├── useVault.ts
│   │   └── useAutoLock.ts
│   ├── lib/
│   │   └── tauri.ts               # Typed invoke() wrappers
│   ├── stores/
│   │   ├── auth-store.ts           # Zustand: auth state
│   │   └── vault-store.ts          # Zustand: entries, search
│   ├── types/
│   │   ├── auth.ts
│   │   └── vault.ts
│   ├── pages/
│   │   ├── LoginPage.tsx
│   │   ├── RegisterPage.tsx
│   │   └── VaultPage.tsx
│   ├── App.tsx
│   ├── main.tsx
│   └── index.css                   # Tailwind entry
├── public/
├── .eslintrc.cjs
├── .prettierrc
├── tailwind.config.ts
├── tsconfig.json
├── tsconfig.node.json
├── vite.config.ts
├── package.json
├── PRD.md
└── README.md
```

---

## Architecture

### High-Level

Two-process architecture:
- **Webview (React/TypeScript)** — all UI rendering, Zustand state, react-router routing
- **Rust backend (Tauri v2)** — all security-critical operations: key derivation, encryption, SQLite, clipboard, file I/O

Communication via Tauri IPC (JSON-RPC). The frontend calls typed `invoke()` wrappers. The backend exposes `#[tauri::command]` functions organized by domain (auth, vault).

### Data Flow — Login

Frontend calls `invoke('login', { password })` → Rust verifies Argon2id hash → reads encrypted vault file → AES-256-GCM decrypts → loads into in-memory rusqlite → returns success → frontend sets auth store → navigates to VaultPage.

### Data Flow — Add Entry

Frontend calls `invoke('add_entry', { title, username, ... })` → Rust INSERTs into in-memory SQLite → re-encrypts entire DB to bytes → writes to vault file on disk → returns entry → frontend updates Zustand vault store.

### Encryption Model

- **At rest:** Vault file is a single binary blob: salt (16B) + auth_hash (32B) + nonce (12B) + AES-256-GCM ciphertext
- **In memory:** Decrypted SQLite, loaded only during an active session
- **On lock:** Rust drops the rusqlite connection, zeroes the encryption key

---

## Code Patterns

### Naming Conventions
- Rust files: `snake_case.rs`, types in `PascalCase`, functions in `snake_case`
- React components: `PascalCase.tsx`, one component per file
- Hooks: `useCamelCase.ts`
- Stores: `kebab-case-store.ts` (file), `camelCaseStore` (variable)
- Types/interfaces: `PascalCase` with no Hungarian prefixes (e.g. `VaultEntry`, not `IVaultEntry`)

### Rust Module Organization
- Each domain (crypto, db, vault, commands) gets its own directory with `mod.rs`
- Public API is re-exported through `lib.rs`
- Errors are unified under `error.rs` using `thiserror`
- All Tauri commands are pure functions — no methods, no self

### React Component Organization
- UI primitives go in `components/ui/` (no business logic, fully reusable)
- Page-level components go in `pages/`
- Feature-specific composites go in `components/features/{feature}/`
- Components use Tailwind utility classes only — no CSS modules or styled-components

### State Management
- Zustand stores are the single source of truth for auth state and vault entries
- Components read from stores, never duplicate state in local `useState` for fetched data
- Auto-lock timer logic lives in `useAutoLock` hook, not in the store

### Error Handling
- Rust: `thiserror` enum with `From` implementations for each error source
- Tauri commands return `Result<T, String>` — errors are strings shown in UI
- Frontend: wrap `invoke()` calls in try/catch, display error via a toast or inline message
- No stack traces in the UI (logged to console in dev only)

### IPC Command Signatures
- Every Tauri command takes a single struct parameter (or plain primitives for simple cases)
- Returns `Result<Payload, String>` where Payload is a serde-serializable struct
- No mutation of global state inside commands — state is passed via Tauri's State management

---

## Testing

- **Rust tests:** `cargo test`
- **Test location:** `src-tauri/tests/` (integration + unit in same directory)
- **Crypto tests:** Known-plaintext round-trip tests for AES-256-GCM encrypt/decrypt. Known-password to known-hash tests for Argon2id.
- **Vault tests:** Create vault, register, login, CRUD operations on in-memory DB
- **Frontend:** No frontend tests for MVP (deferred)

---

## Validation

Before committing, verify:

```bash
cargo test                                          # Rust tests pass
cargo clippy -- -D warnings                          # No clippy warnings
npx tsc --noEmit                                    # TypeScript strict mode clean
npm run lint                                        # ESLint clean
cargo fmt --check                                   # Rust formatting
```

---

## Key Files

| File | Purpose |
|---|---|
| `src-tauri/src/main.rs` | Tauri app builder, plugin registration, command registration |
| `src-tauri/src/crypto/hash.rs` | Argon2id: `derive_keys(password) -> (auth_hash, enc_key)` |
| `src-tauri/src/crypto/cipher.rs` | AES-256-GCM: `encrypt(plaintext, key) -> ciphertext`, `decrypt(ciphertext, key) -> plaintext` |
| `src-tauri/src/vault/encryptor.rs` | Vault file read/write with encryption boundary |
| `src-tauri/src/commands/auth.rs` | `register`, `login`, `lock_vault` Tauri commands |
| `src-tauri/src/commands/vault.rs` | `list_entries`, `add_entry`, `update_entry`, `delete_entry`, `generate_password` Tauri commands |
| `src/stores/auth-store.ts` | Zustand auth store (isAuthenticated, login, logout) |
| `src/stores/vault-store.ts` | Zustand vault store (entries, search, add/update/delete) |
| `src/lib/tauri.ts` | Typed invoke() wrappers for all Rust commands |
| `PRD.md` | Full product requirements document |

---

## On-Demand Context

| Topic | File |
|---|---|
| Full product requirements | `PRD.md` |
| Project setup instructions | `instructions.md` |
| Skills and workflows | `.agents/skills/` |
| OpenCode configuration | `.opencode/` |

---

## Notes

- This project is **pre-implementation** — AGENTS.md describes the intended architecture based on the PRD
- The vault file (`vault.dat`) is stored in the Tauri app data directory, not in the repo
- No mobile or cloud sync for MVP
- Rust crypto uses audited crates (argon2, aes-gcm) — do not implement custom crypto
- The vault is single-user — no username/email, just a master password
- Tailwind CSS v4 uses the new `@import "tailwindcss"` syntax (not the v3 `@tailwind` directives)
- Tauri v2 uses `tauri.conf.json` (not the v1 `Tauri.toml`)
