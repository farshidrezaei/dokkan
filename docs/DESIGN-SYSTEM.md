# Design System — Dokkan (`--dk-*`)

Dokkan uses an **Operate-mode, Senior-First** visual system engineered for bright shop counters, high legibility, and zero cognitive clutter.

---

## 1. `--dk-*` Token Namespace

All color, surface, border, and typography decisions flow exclusively through `--dk-*` CSS custom properties in `app/assets/css/main.css` (mapped into Tailwind v4 `@theme`). Literal hex values inside Vue components or TypeScript files are forbidden.

| Token | Role | Dokkan Light (Default) | Dokkan Dark |
|---|---|---|---|
| `--dk-background` | Main canvas background | `#F8FAFC` | `#0B1120` |
| `--dk-surface` | Cards, panels, modals (opaque) | `#FFFFFF` | `#111827` |
| `--dk-surface-elevated` | Sidebar, toolbars, table headers | `#F1F5F9` | `#1E293B` |
| `--dk-surface-hover` | Interactive hover states on surfaces | `#E2E8F0` | `#293548` |
| `--dk-border` | Structural 1px borders & dividers | `#CBD5E1` | `#334155` |
| `--dk-border-subtle` | Soft table row dividers | `#E2E8F0` | `#1E293B` |
| `--dk-foreground` | Primary high-contrast ink | `#0F172A` | `#F8FAFC` |
| `--dk-muted` | Secondary labels & metadata | `#475569` | `#94A3B8` |
| `--dk-primary` | Primary action & active navigation | `#0F766E` | `#14B8A6` |
| `--dk-primary-hover` | Primary hover state | `#0D9488` | `#2DD4BF` |
| `--dk-primary-foreground` | Text/icons on `--dk-primary` | `#FFFFFF` | `#042F2E` |
| `--dk-accent` | Secondary highlight / focus accent | `#1D4ED8` | `#60A5FA` |
| `--dk-ring` | Global `:focus-visible` ring color | `#0F766E` | `#2DD4BF` |
| `--dk-success` | Paid, in-stock, ready-for-pickup | `#047857` | `#34D399` |
| `--dk-warning` | Low stock, stale price alert | `#B45309` | `#FBBF24` |
| `--dk-danger` | Destructive actions, debt, out-of-stock | `#B91C1C` | `#F87171` |
| `--dk-info` | In-repair status, informational cues | `#0369A1` | `#38BDF8` |

---

## 2. Senior-First Typography & Numerics

- **Font Family**: `Vazirmatn` (self-hosted/bundled for offline use via `@fontsource/vazirmatn` or local static assets).
- **Minimum Sizes**:
  - Body text: `16px` (`1rem`), line-height `1.65`.
  - Form inputs & primary buttons: minimum height `44px` (`min-h-11`), text `16px`–`18px`.
  - Financial numbers & dates: `font-variant-numeric: tabular-nums` (`tabular-nums`) for clean vertical column alignment.
- **Zero-Count Mistake Guard**: Every currency input renders a live **Persian amount-in-words** helper below the field (`formatCurrencyInWords`).

---

## 3. Component & Surface Contracts

- **Nuxt UI First & Semantic Token Bridge**: Use `UApp`, `USidebar` (`variant="inset"`, `collapsible="icon"`), `UNavigationMenu`, `UForm`, `UFormField`, `UInput`, `UInputNumber`, `USelect`, `USwitch`, `UTabs`, `UTable`, `UEmpty`, `UModal`, `UBadge`, `USkeleton`, `UToast`, `UAlert`, `UCard`, `UColorPicker`. `app/assets/css/main.css` bridges Nuxt UI's semantic CSS tokens (`--ui-primary`, `--ui-color-primary-500/600`, `--ui-bg`, `--ui-bg-elevated`, `--ui-bg-accented`, `--ui-border`, `--ui-text`, `--ui-error`, etc.) directly to `--dk-*` and sets `color-scheme: light` / `dark`. `app/utils/themeContrast.ts` provides curated WCAG-compliant `THEME_PRESETS`, auto-detects light/dark mode from background luminance, auto-resolves accessible `--dk-primary-foreground`, and displays live `>= 4.5:1` contrast feedback in `SettingsThemeSection.vue`.
- **Accessibility & Senior-First UX (`WCAG 2.2 AA`)**:
  - Keyboard skip-to-main link (`#main-content`) in `app/layouts/default.vue` plus `scroll-padding-top` clearance below the pinned `h-12` app bar.
  - All interactive catalog tiles (`SalesProductCatalog`) and chart periods (`CashflowBarChart`) are semantic `<button type="button">` elements with `:focus-visible` rings; decorative icons set `aria-hidden="true"` and icon-only controls carry localized `:aria-label`s.
  - `@media (prefers-reduced-motion: reduce)` and `motion-reduce:*` utilities disable unnecessary animations/transitions automatically.
  - Progressive disclosure via `UTabs`: Inventory separates **Products** and **Categories** (`CategoryManagementPanel`), and Settings separates **Appearance**, **Shop Profile & Print**, and **Security PIN** (`SettingsThemeSection`, `SettingsShopProfileForm`, `SettingsSecurityPinForm`).
- **Input Masking & Zod Field Validation**: All forms bind `UForm :validate="validateWithZodSchema(...)"` for inline per-field Zod validation alongside Rust backend validators. Phone numbers (`MaskedPhoneInput`), PINs (`MaskedPinInput`), Jalali dates (`MaskedJalaliDateInput`), and currency amounts (`CurrencyInput`) apply live Persian digit masking.
- **RTL Logical Properties Only**: Always use `ms-*`, `me-*`, `ps-*`, `pe-*`, `text-start`, `text-end`. Never use `ml-*`, `mr-*`, `text-left`, `text-right`.
- **Zero-CLS Skeleton Standard**: Every loading state uses `USkeleton` matching exact resolved geometry and interactive summary strips (e.g., chart hover/focus bar) reserve minimum height (`min-h-11`). No generic loading spinners or "در حال بارگذاری..." text in content regions.
- **Modal Surface & Zero Horizontal Scroll Contract**: `app/app.config.ts` sets opaque `bg-[var(--dk-surface)] border border-[var(--dk-border)] shadow-2xl rounded-2xl flex flex-col overflow-hidden` on `modal.slots.content` and `overflow-y-auto overflow-x-hidden` on modal bodies, paired with `min-w-0` on grid/form children so modals never scroll horizontally.
- **Frameless Custom App Bar**: Native OS window decorations are disabled (`decorations: false`). `app/components/layout/ApplicationTitleBar.vue` provides a pinned RTL title bar with drag region and minimize/maximize/close controls (`useWindowControls`).
- **Offline SVG Icon Bundle**: `@nuxt/icon` is configured with `provider: 'none'`, `fallbackToApi: false`, `mode: 'svg'`, and `clientBundle.scan` over `app/**/*.{vue,ts}` so all `lucide` icons render 100% offline with zero network calls.
- **No Emoji Icons**: Use consistent vector SVG icons (`lucide` via Nuxt UI `UIcon`), always paired with clear Persian text labels on primary actions.

---

## 4. Print Styles (`@media print`)

- `PrintableReceipt.vue` teleports `.dk-print-only` directly to `<body>`, and `@media print` hides everything else (`body > *:not(.dk-print-only)`, `.dk-no-print`, including open modals) while enforcing crisp black-on-white output regardless of active UI theme.
- `usePrintableDocument` triggers Tauri's native `plugin:webview|print` via `printActiveWebview()` (covering Linux WebKitGTK where `window.print()` is a no-op, as well as Windows WebView2) after animation frame paint settles.
- Supported paper profiles:
  - **`thermal_80mm`**: `80mm` width receipt/repair claim slip, high-contrast black-on-white.
  - **`a5` / `a4`**: Full invoice / repair slip with shop header, item table, totals, and customer notes.
