# System Architecture — Dokkan

Dokkan follows a **Modular Monolith** architecture split cleanly across two runtimes communicating exclusively over typed Tauri IPC commands and events.

---

## 1. Layer Boundaries

```text
Nuxt 4 Frontend (app/)
  ├── pages/ & layouts/        (Route composition, zero business math)
  ├── components/<domain>/     (Nuxt UI presentation, emits actions)
  ├── composables/             (IPC calls, barcode listener, notifications, theme)
  ├── stores/                  (Pinia reactive state caches)
  ├── schemas/                 (Zod pre-flight validation schemas -> fa.json error keys)
  ├── types/ & utils/          (Strict TS contracts, Jalali & Persian currency helpers)
  └── assets/css/              (Tailwind v4 + --dk-* design tokens + print styles)
          │
          ▼  Typed Tauri IPC (invoke / listen)
Rust Backend (src-tauri/src/)
  ├── commands/                (Thin IPC boundary: deserialize, call services, map errors)
  ├── application/             (Use-case orchestration, transaction coordination)
  ├── services/                (Backup scheduler, print payload builders, reports aggregator)
  ├── domain/                  (Pure entities in models/, enums, pricing math, validation/, error.rs)
  ├── infrastructure/          (SQLite handle, migrations.rs, domain *_repository/ modules, filesystem I/O)
  ├── configuration/           (App paths, defaults, configuration persistence)
  └── events/                  (Typed backend -> frontend notifications)
```

---

## 2. Dependency Rules (Non-Negotiable)

1. **`commands/`** may ONLY call `application/` or `services/` and map errors. Never run SQL or filesystem I/O directly inside a command handler.
2. **`domain/`** has ZERO dependencies on Tauri, SQLite, or filesystem. Pure Rust logic and table-driven unit tests live here.
3. **`infrastructure/`** owns SQLite connections, migrations, atomic file writes, and `VACUUM INTO` backup execution.
4. **Vue `.vue` components** never call `@tauri-apps/api` directly; all IPC calls go through `composables/` or `stores/` after `schemas/` Zod `safeParse()` succeeds.

---

## 3. Data & Security Flow

1. User submits form -> Zod schema validates in frontend (`app/schemas/`) -> displays localized `fa.json` field errors if invalid.
2. Valid payload crosses IPC (`app/composables/useTauriCommands.ts`) -> Tauri command (`src-tauri/src/commands/*_commands.rs`) delegates to application service (`src-tauri/src/application/*_service.rs`) -> `domain::validation::validate_*` re-validates every input independently.
3. Domain logic executes inside an atomic SQLite transaction (`DatabaseHandle::with_transaction`) and logs immutable audit trails (`price_history`, `stock_movements`, `customer_ledger_entries`).
4. Typed DTO returns to frontend; `ApplicationErrorPayload` maps cleanly to localized user feedback via `formatApplicationError`.
