# Product Requirements Document: Password Vault

## 1. Executive Summary

Password Vault is a secure, minimalist desktop password manager built with Tauri v2. It stores user credentials in a fully encrypted SQLite vault, protected by a master password using Argon2id key derivation and AES-256-GCM authenticated encryption. The application provides registration, login, and a clean vault interface for managing passwords with search, generation, and auto-lock capabilities.

The core value proposition is security without complexity — enterprise-grade encryption wrapped in a beautiful, distraction-free UI built with React + Tailwind CSS.

**MVP Goal:** Deliver a functional desktop password manager where a user can register with a master password, log in, store/retrieve/search passwords, generate strong passwords, and rely on automatic lock protection.

## 2. Mission

**Mission Statement:** Provide individuals with a simple, beautiful, and secure place to manage their digital secrets — where security is invisible and the interface stays out of the way.

**Core Principles:**
- **Security by design** — encryption, key derivation, and session management are architectural foundations, not bolt-ons
- **Minimalism** — every pixel and interaction serves a purpose; no clutter, no noise
- **Offline-first** — the vault lives on the user's machine; no cloud dependency
- **Transparency** — open-source, auditable crypto, no telemetry
- **Local sovereignty** — the user controls their data; no third-party servers

## 3. Target Users

**Primary Persona: Alex — The Privacy-Conscious Professional**
- Age 28–45, comfortable with technology but not a security expert
- Desktop user (macOS/Windows/Linux)
- Pain points: uses the same password across sites, worried about breaches, finds existing password managers complex or overpriced
- Needs: simple setup, automatic lock, clean UI, fast search

**Secondary Persona: Jordan — The Developer**
- Age 25–40, very technically comfortable, may want to audit the code
- Dislikes cloud-dependent password managers, wants local-first control
- Needs: open-source, portable vault file, strong crypto defaults

## 4. MVP Scope

### ✅ In Scope

**Core Functionality:**
- ✅ User registration with master password (Argon2id hashed)
- ✅ User login with master password verification
- ✅ Dashboard/vault view showing all stored entries
- ✅ Add new password entry (title, username, password, URL, notes)
- ✅ View entry details with masked password and show/hide toggle
- ✅ Edit existing entry
- ✅ Delete entry with confirmation dialog
- ✅ Search entries by title/username/URL
- ✅ Built-in password generator (configurable length, character sets)
- ✅ Copy password to clipboard with 30-second auto-clear

**Security:**
- ✅ Full-vault AES-256-GCM encryption
- ✅ Argon2id key derivation (two outputs: auth hash + encryption key)
- ✅ SQLite vault held in-memory, decrypted only during active session
- ✅ Auto-lock on configurable inactivity timeout (default 5 minutes)
- ✅ Immediate lock on window blur
- ✅ Clipboard auto-clear after 30 seconds

**UI/UX:**
- ✅ Dark/light theme toggle (persisted in localStorage)
- ✅ Responsive single-window desktop layout
- ✅ Smart redirect: vault missing → Register, vault exists → Login
- ✅ Minimalist Tailwind CSS design

**Technical:**
- ✅ Tauri v2 scaffolding
- ✅ TypeScript + React frontend
- ✅ Zustand for state management
- ✅ react-router-dom for routing
- ✅ Rust backend commands for all CRUD, crypto, and clipboard operations
- ✅ User-friendly error handling

### ❌ Out of Scope (Post-MVP)

- ❌ Cloud sync / multi-device vault
- ❌ Browser extension / autofill
- ❌ Password health reports
- ❌ Breach monitoring
- ❌ TOTP/2FA code generation
- ❌ Secure notes (beyond password entries)
- ❌ Vault export/import (CSV, JSON)
- ❌ Biometric unlock
- ❌ Mobile app
- ❌ Multi-user / family sharing
- ❌ Emergency access / recovery codes
- ❌ Auto-fill within the OS
- ❌ CLI interface

## 5. User Stories

**P1 — Registration:** As a new user, I want to create an account with a master password, so that my vault is encrypted and protected.

**Example:** Alex opens Password Vault for the first time, sees the registration form, enters a strong master password, and clicks "Create Vault." The app creates an encrypted vault file and redirects to the login page.

**P2 — Login:** As a returning user, I want to log in with my master password, so that I can access my stored credentials.

**Example:** Alex opens the app, enters their master password, clicks "Unlock." The app verifies the Argon2id hash, decrypts the vault into memory, and shows the vault dashboard.

**P3 — Add Entry:** As a user, I want to add a new password entry with title, username, password, URL, and notes, so that I can save credentials for a service.

**Example:** Alex clicks "+ Add", fills "Netflix" / "alex@email.com", generates a 20-character password, pastes the URL, adds notes, clicks Save. The entry appears in the vault list.

**P4 — View & Copy:** As a user, I want to view an entry's details and copy the password to clipboard, so that I can log into a website.

**Example:** Alex clicks the "Netflix" entry, sees details with password masked. Clicks the copy icon. Password is copied; clipboard clears after 30 seconds.

**P5 — Search:** As a user, I want to search my vault by title or username, so that I can quickly find credentials without scrolling.

**Example:** Alex types "face" in the search bar; the vault filters to show only "Facebook" and "Facebook Ads Manager."

**P6 — Edit & Delete:** As a user, I want to edit or delete outdated entries, so that my vault stays accurate.

**Example:** Alex changes their GitHub password, opens the entry, edits it, saves. Then deletes an old MySpace account with a confirmation dialog.

**P7 — Password Generator:** As a user, I want to generate a strong random password from within the app, so that I don't have to think of one myself.

**Example:** Alex clicks "Generate" in the add-entry form, gets a 24-character password with symbols, accepts it into the password field.

**P8 — Auto-Lock:** As a user who walks away from their desk, I want the vault to lock automatically, so that no one else can see my passwords.

**Example:** Alex leaves for lunch; after 5 minutes of inactivity (or instantly on alt-tab), the vault locks. Returning, Alex sees the login screen and must re-enter the master password.

## 6. Core Architecture & Patterns

### High-Level Architecture

The application follows a two-process architecture:
- **Webview frontend (React/TypeScript)** — handles all UI rendering, state management via Zustand, and routing via react-router-dom
- **Rust backend (Tauri v2)** — owns all security-critical operations: Argon2id key derivation, AES-256-GCM encryption/decryption, SQLite database management via rusqlite, clipboard operations, and file I/O for the encrypted vault file

Communication between frontend and backend happens through Tauri's JSON-RPC IPC bridge. The frontend calls typed commands via invoke() and receives serialized responses.

### Key Design Patterns

- **Command pattern** — each Tauri command is a discrete operation with typed parameters and return values, organized by domain (auth commands, vault commands)
- **Repository/single-responsibility** — vault file read/write and encryption are isolated in an "encryptor" module that commands delegate to
- **Store pattern (Zustand)** — frontend state is centralized in two stores (auth, vault) that components consume without prop drilling
- **Guard pattern** — auth state wraps vault routes; unauthenticated users are redirected to login
- **Encryption-at-rest** — vault exists as encrypted bytes on disk; decrypted into memory only during an active session; dropped on lock

### Data Flow — Login

User enters master password → frontend invokes a login command → Rust Argon2id-hashes the password with the stored salt → compares to stored auth hash → on match, reads the encrypted vault file from disk, AES-256-GCM decrypts it, loads the plaintext SQLite database into memory → returns success → frontend sets auth store to authenticated and navigates to vault page.

### Data Flow — Add Entry

User fills the entry form → frontend invokes an add_entry command → Rust INSERTs into the in-memory SQLite database → re-encrypts the entire database to bytes → writes encrypted bytes to disk → returns the created entry → frontend updates the Zustand vault store, UI re-renders.

## 7. Features Breakdown

### Vault Encryption Engine (Rust)

AES-256-GCM authenticated encryption. Each encryption generates a fresh random 96-bit nonce. The output format is nonce (12 bytes) concatenated with ciphertext, stored as the vault file body.

### Key Derivation & Auth (Rust)

Argon2id with three iterations, 64MB memory, and parallelism of 4. The same master password produces two derived outputs: a 256-bit auth hash (stored for login verification) and a 256-bit encryption key (used for AES-256-GCM). This is achieved by using distinct context bytes in the Argon2id input for each derivation.

### Password Generator (Rust)

Generates cryptographically random passwords with configurable length (8–128, default 20) and toggleable character sets (uppercase, lowercase, digits, symbols). Uses the rand crate.

### Clipboard Manager (Rust)

Copies a password to the system clipboard via Tauri's clipboard plugin. Immediately spawns a delayed task that clears the clipboard after 30 seconds. This task fires even if the app is in the background.

### Vault File Format

A single binary file containing: salt (for Argon2id) + auth hash + nonce + AES-256-GCM encrypted SQLite database bytes. This single-file approach makes backup and restore trivial.

### Auto-Lock

Two triggers: (1) inactivity timer (default 5 minutes, configurable) that resets on mouse/keyboard events, (2) immediate lock when the Tauri window loses focus (blur event). On lock, Rust drops the in-memory database connection and zeroes out the encryption key. The frontend redirects to the login screen.

## 8. Technology Stack

### Frontend

| Technology | Version | Purpose |
|---|---|---|
| TypeScript | 5.x | Type safety |
| React | 18.x | UI library |
| Vite | 6.x | Build and dev server |
| Tailwind CSS | 4.x | Styling |
| react-router-dom | 7.x | Client-side routing |
| Zustand | 5.x | State management |
| lucide-react | latest | Icon library |
| @tauri-apps/api | 2.x | Tauri JavaScript bindings |

### Backend (Rust Crates)

| Crate | Version | Purpose |
|---|---|---|
| tauri | 2.x | Desktop application framework |
| rusqlite (with bundled feature) | 0.32+ | SQLite database engine |
| argon2 | 0.5+ | Argon2id password hashing and key derivation |
| aes-gcm | 0.10+ | AES-256-GCM authenticated encryption |
| rand | 0.8+ | Cryptographic random number generation |
| uuid | 1.x | Vault entry unique identifiers |
| serde / serde_json | 1.x | JSON serialization for IPC |
| thiserror | 2.x | Error type definitions |
| chrono | 0.4+ | Timestamp generation |
| tauri-plugin-clipboard-manager | 2.x | System clipboard access |

### Development Tooling

| Tool | Purpose |
|---|---|
| ESLint | TypeScript linting |
| Prettier | Code formatting |
| Rustfmt | Rust code formatting |
| Clippy | Rust linting |
| Cargo test | Rust unit/integration tests |
| GitHub Actions | CI pipeline (lint, typecheck, test, build) |

## 9. Security & Configuration

### Authentication

Single master password model — no username or email (single-user desktop app). On registration, the master password is hashed via Argon2id and stored alongside the random salt in the vault file header. On login, the same derivation is performed and compared. Session state is held as a boolean flag in the Zustand store combined with the DOM activity timer. When the vault locks, Rust drops the in-memory SQLite connection and zeroes the encryption key — no tokens or session artifacts persist on disk.

### Vault File

Stored in the Tauri application data directory. The file is a single binary blob. Salt and auth hash live in the file header. Everything else — all entries, metadata, schema — is within the encrypted payload. There is no plaintext metadata on disk except the file's existence.

### Configuration Storage

| Setting | Storage Location | Default |
|---|---|---|
| Auto-lock timeout (minutes) | localStorage via Zustand persist | 5 |
| Theme (dark/light) | localStorage | system preference |
| Password generator length | localStorage | 20 |

### Deployment

Build targets: .deb and .AppImage for Linux, .dmg for macOS, .msi for Windows. No external runtime dependencies; Rust compiles to a native binary and the webview is OS-provided. For MVP, distribution is manual download only; Tauri's built-in updater can be added in a future phase.

## 10. API Specification

The "API" is a set of Tauri IPC commands — JSON-RPC style calls from the React frontend to the Rust backend.

### Command Summary

| Command | Inputs | Returns | Description |
|---|---|---|---|
| register | password | success/error | Creates vault file with hashed master password |
| login | password | success/error | Verifies password, decrypts vault into memory |
| list_entries | search (optional) | array of entries | Returns all entries, filtered by search term |
| add_entry | title, username, password, url (opt), notes (opt) | single entry | Creates entry, re-encrypts vault to disk |
| update_entry | id, optional fields | updated entry | Modifies entry fields, re-encrypts vault |
| delete_entry | id | success/error | Removes entry, re-encrypts vault |
| generate_password | length, char set toggles | password string | Returns a cryptographically random password |
| lock_vault | none | success | Drops in-memory DB, zeroes keys, signs out frontend |

### Typed Interfaces

Each entry is a typed object containing: a UUID string identifier, title, username, password (decrypted in memory only), URL, notes, and ISO 8601 timestamps for creation and last update.

Commands accept JSON-compatible parameters and return JSON responses wrapped in a result type — success payload or error string. The frontend's lib/tauri.ts module provides type-safe wrapper functions for every command.

## 11. Success Criteria

### MVP Launch Definition

The MVP is complete when a user can:

- ✅ Install and launch the application on their operating system
- ✅ Register with a master password and create an encrypted vault
- ✅ Log in with the correct master password (rejected with wrong password)
- ✅ View an empty vault dashboard after login
- ✅ Add a new password entry (title, username, password, URL, notes)
- ✅ See the entry in the vault list
- ✅ View entry details with masked password
- ✅ Toggle password visibility
- ✅ Copy password to clipboard
- ✅ Clipboard clears after 30 seconds
- ✅ Search entries by title or username
- ✅ Edit an existing entry
- ✅ Delete an entry with confirmation dialog
- ✅ Generate a random password from the add/edit form
- ✅ Vault auto-locks after inactivity (default 5 minutes)
- ✅ Vault locks immediately on window blur
- ✅ Re-login after lock restores vault state
- ✅ Toggle between dark and light theme
- ✅ App handles errors gracefully (wrong password, empty fields, file corruption)

### Quality Indicators

| Metric | Target |
|---|---|
| Cold start time (first launch) | Under 2 seconds |
| Login time | Under 1 second (Argon2id targets ~500ms on modern hardware) |
| Add/update/delete entry | Under 100ms |
| Search response | Under 50ms |
| Binary size | Under 15 MB |
| Rust test coverage on crypto modules | Above 80% |
| TypeScript strict mode | Zero errors |
| Clippy warnings | Zero |

### UX Goals

- No more than 2 clicks to reach any core action (copy, add, search)
- Zero learning curve for basic operations
- All error messages are human-readable (no stack traces in UI)
- Consistent spacing, typography, and color palette throughout

## 12. Implementation Phases

### Phase 1: Scaffold & Core Crypto (Days 1–2)

**Goal:** Establish the project skeleton with Tauri v2 + React + TypeScript compiling and running. Implement the core cryptographic primitives with unit tests.

**Deliverables:**
- [ ] Initialize Tauri v2 project with React + TypeScript + Vite
- [ ] Configure Tailwind CSS, react-router-dom, and Zustand
- [ ] Set up Rust module structure (commands, crypto, db, vault, error)
- [ ] Implement Argon2id key derivation producing both auth hash and encryption key
- [ ] Implement AES-256-GCM encrypt and decrypt functions
- [ ] Implement the password generator
- [ ] Write unit tests for the crypto module
- [ ] Set up ESLint, Prettier, Clippy configuration
- [ ] Configure GitHub Actions CI (lint, typecheck, test)

**Validation:**
- ✅ Rust test suite passes for all crypto functions
- ✅ Tauri dev server opens an empty window with Vite hot module reload
- ✅ Clippy produces zero warnings
- ✅ Known plaintext survives encrypt-then-decrypt round-trip

### Phase 2: Vault Engine & Auth (Days 3–4)

**Goal:** Build the vault file format, implement registration and login flows, and wire up the Rust database layer.

**Deliverables:**
- [ ] Design vault file format (single binary: salt + auth hash + nonce + encrypted DB bytes)
- [ ] Implement vault file read and write with encryption boundary
- [ ] Implement SQLite schema and migrations (entries table, metadata table)
- [ ] Implement the register command
- [ ] Implement the login command
- [ ] Implement in-memory rusqlite connection lifecycle management
- [ ] Build LoginPage and RegisterPage React components
- [ ] Implement Zustand auth store
- [ ] Wire up react-router with smart redirect based on vault file existence
- [ ] Implement the lock_vault command and frontend auto-lock timer
- [ ] Implement blur-lock via Tauri window event listener

**Validation:**
- ✅ Register creates a vault file; login with same password succeeds
- ✅ Login with wrong password shows a descriptive error
- ✅ Vault file contents are indistinguishable from random bytes
- ✅ Lock command clears in-memory state; re-login restores it
- ✅ Window blur triggers immediate lock

### Phase 3: Vault CRUD & UI (Days 5–7)

**Goal:** Complete all vault management features and build the polished user interface.

**Deliverables:**
- [ ] Implement the list_entries command with optional search
- [ ] Implement the add_entry command
- [ ] Implement the update_entry command
- [ ] Implement the delete_entry command
- [ ] Build VaultPage layout (sidebar, entry list, detail panel)
- [ ] Build reusable UI primitives (Button, Input, Dialog, Card)
- [ ] Build EntryCard component (title, username, masked password, actions)
- [ ] Build EntryForm component (add/edit mode with all fields)
- [ ] Build search bar with debounced input
- [ ] Build password generator UI integrated into the form
- [ ] Implement clipboard copy with 30-second auto-clear
- [ ] Add confirmation dialog for delete actions
- [ ] Implement dark/light theme toggle
- [ ] Add loading states and inline error handling

**Validation:**
- ✅ Full CRUD cycle works: add, appears, edit, updated, delete, gone
- ✅ Search filters entries in real-time
- ✅ Copy, paste elsewhere, wait 30 seconds, clipboard is cleared
- ✅ Generated password populates the form field
- ✅ Theme selection persists across app restart

### Phase 4: Polish & Distribution (Days 8–9)

**Goal:** Production-ready error handling, edge cases, and platform-specific packaging.

**Deliverables:**
- [ ] Comprehensive error handling (wrong password, corrupted vault, I/O failures)
- [ ] Handle edge cases: empty vault, rapid clicks, very long inputs
- [ ] Window size and position persistence
- [ ] Application icons (generated via Tauri's icon tooling)
- [ ] Tauri window configuration (minimum size, title, decorations)
- [ ] Build for Linux, macOS, Windows
- [ ] Smoke tests on each target platform
- [ ] Write README with usage instructions
- [ ] Add a license file

**Validation:**
- ✅ Tauri build succeeds for the target platform
- ✅ Clean install on each OS → fresh register → full workflow passes
- ✅ Corrupted vault file produces a graceful error, not a crash
- ✅ App launches with correct window dimensions and title

## 13. Future Considerations

- **Cloud Sync** — Encrypted vault synced via Dropbox, iCloud, Nextcloud, or a custom sync provider. Only the already-encrypted vault file leaves the device.
- **Browser Extension** — Native messaging bridge between the desktop app and browser for autofill on web pages.
- **TOTP Generator** — Store TOTP seeds and display rolling 6-digit codes within each entry.
- **Password Health** — Local analysis of vault entries for weak, reused, or compromised passwords (no external API calls).
- **Biometric Unlock** — Use OS-level biometric APIs (Touch ID, Windows Hello) to unlock the vault without typing the master password.
- **Vault Export/Import** — CSV export for migration to other managers; encrypted JSON backup for disaster recovery.
- **Multiple Vaults** — Separate vault profiles for work versus personal credentials.
- **Tags and Folders** — Organizational structure beyond flat list plus search.
- **Mobile App** — Tauri v2 supports mobile compilation; the Rust core can be shared with iOS and Android builds.

## 14. Risks & Mitigations

| Risk | Impact | Likelihood | Mitigation |
|---|---|---|---|
| Wrong master password means permanent data loss | Critical — all passwords lost | Medium | Add re-enter confirmation step at registration. On login, clearly state that the password cannot be recovered. Document this in the UI. |
| Corrupted vault file | High — all data lost | Low | Keep the previous vault version as a .bak file before each write. On read error, offer to restore the backup. |
| Argon2id 64MB memory cost causes issues on low-end machines | Medium — slow login or out-of-memory | Low | Default parameters target ~500ms. Make memory and time cost configurable. Offer a 32MB fallback if allocation fails at 64MB. |
| Clipboard auto-clear doesn't fire if the app is closed | Medium — password remains on the clipboard | Low | Tauri's window close event or Rust's Drop implementation can fire the clear on shutdown. Future enhancement: register a system-level clipboard listener. |
| Tauri v2 breaking changes or plugin instability | High — blocks development | Medium | Pin exact crate versions in Cargo.toml. Monitor Tauri changelog. Have a fallback for manual clipboard management without the plugin. |

## 15. Appendix

### Repository Structure (Final)

```
password-vault/
├── .github/workflows/
│   ├── ci.yml
│   └── release.yml
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── commands/ (auth.rs, vault.rs, mod.rs)
│   │   ├── crypto/ (hash.rs, cipher.rs, mod.rs)
│   │   ├── db/ (connection.rs, migrations.rs, mod.rs)
│   │   ├── vault/ (encryptor.rs, models.rs, mod.rs)
│   │   └── error.rs
│   ├── tests/ (crypto_test.rs, vault_test.rs)
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── capabilities/default.json
│   └── icons/
├── src/
│   ├── components/
│   │   ├── ui/ (Button, Input, Dialog, Card)
│   │   ├── layout/ (AppShell, Header)
│   │   └── features/
│   │       ├── auth/ (LoginForm, RegisterForm)
│   │       └── vault/ (EntryList, EntryCard, EntryForm)
│   ├── hooks/ (useAuth, useVault, useAutoLock)
│   ├── lib/ (tauri.ts)
│   ├── stores/ (auth-store, vault-store)
│   ├── types/ (auth, vault)
│   ├── pages/ (LoginPage, RegisterPage, VaultPage)
│   ├── App.tsx
│   ├── main.tsx
│   └── index.css
├── public/
├── .env.example
├── .eslintrc.cjs
├── .prettierrc
├── tailwind.config.ts
├── tsconfig.json
├── tsconfig.node.json
├── vite.config.ts
├── package.json
└── PRD.md
```

### Key Dependencies

- Tauri v2 — desktop application framework
- React 18 — UI library
- Tailwind CSS v4 — styling
- Zustand — state management
- argon2 crate — Argon2id key derivation
- aes-gcm crate — AES-256-GCM encryption
- rusqlite crate — SQLite database engine

### Assumptions Made

1. Single-user desktop application (no multi-account, no server)
2. Salt and auth hash are stored in the vault file header (not a separate file)
3. Window size and position persistence is deferred to Phase 4
4. No system tray or minimize-to-tray for MVP
5. Rust crypto is assumed safe without external audit for MVP scope
6. The user has the Rust toolchain installed for development (as stated in the project instructions)
