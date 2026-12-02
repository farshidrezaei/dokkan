<p align="center">
  <img src="./public/logo.png" alt="لوگوی دکان — Dokkan Logo" width="140" />
</p>

<h1 align="center">دکان (Dokkan)</h1>

<p align="center">
  <strong>نرم‌افزار دسکتاپ آفلاین، فارسی‌زبان و متن‌باز مدیریت فروشگاه و تعمیرگاه</strong><br />
  Offline-first, Persian-native (RTL), senior-friendly desktop shop management application.
</p>

<p align="center">
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-MIT-teal.svg" alt="License: MIT" /></a>
  <img src="https://img.shields.io/badge/Tauri-2.0-blue.svg" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/Nuxt-4-00DC82.svg" alt="Nuxt 4" />
  <img src="https://img.shields.io/badge/SQLite-Offline%20First-003B57.svg" alt="SQLite" />
  <img src="https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-informational.svg" alt="Platforms" />
</p>

<p align="center">
  <a href="#معرفی-فارسی">راهنمای فارسی</a> •
  <a href="#english-overview">English Overview</a> •
  <a href="#نصب-و-بروزرسانی-کاربران">نصب و بروزرسانی</a> •
  <a href="#راه‌اندازی-محیط-توسعه">شروع توسعه</a> •
  <a href="#مستندات">مستندات</a>
</p>

---

## معرفی فارسی

**دکان** یک برنامه دسکتاپ ۱۰۰٪ آفلاین، سریع و ساده برای مدیریت فروشگاه‌های کوچک و تعمیرگاه‌ها (الکتریکی، ابزارآلات، لوازم یدکی، موبایل و تعمیرات و خواربارفروشی) است که با تمرکز بر **خوانایی بالا و کاربری آسان برای مغازه‌داران** طراحی شده است.

### امکانات کلیدی

- **انبارداری و قیمت‌گذاری ضد تورم**: مدیریت کالا و دسته‌بندی، واحد شمارش متنوع، ویژگی‌های سفارشی، جستجوی فوری و بارکدخوان (`USB HID`)، هشدار کمبود موجودی و قیمت‌های قدیمی، ثبت فاکتور خرید و تغییر درصدی گروهی قیمت‌ها با رندسازی هوشمند و تاریخچه تغییرات.
- **صندوق فروش سریع (POS) و فاکتورها**: ثبت فروش با اسکن بارکد یا انتخاب کالا، پرداخت نقدی، کارتخوان، کارت‌به‌کارت و نسیه، سبدهای معلق، مرجوعی جزئی، ابطال فاکتور و صفحه اختصاصی مدیریت فاکتورها.
- **مدیریت تعمیرات (اختیاری)**: ثبت قبض تعمیر، پیگیری وضعیت دستگاه، مصرف و برگشت خودکار قطعات یدکی از انبار و تسویه حساب هنگام تحویل.
- **مشتریان و دفتر حساب نسیه**: جستجو با نام یا موبایل، جلوگیری از ثبت مشتری تکراری با شماره یکسان، فیلتر بدهکاران، ثبت دریافت/بدهی دستی و مشاهده سوابق خرید و تعمیرات.
- **گزارش‌های مالی شمسی**: گزارش دخل و خرج روزانه، هفتگی، ماهانه، سالانه و بازه دلخواه به تقویم جلالی، نمودار فروش دسته‌بندی‌ها، ثبت هزینه‌ها و خروجی `CSV`.
- **چاپ و خروجی استاندارد**: پشتیبانی از چاپ حرارتی (`80mm`) و برگه‌های `A5` / `A4` برای فاکتور فروش، قبض تعمیر و صورت‌حساب مشتری.
- **امنیت و پشتیبان‌گیری خودکار**: قفل پین‌کد مالک با رمزنگاری `Argon2id` و محدودسازی تلاش ناموفق، به همراه پشتیبان‌گیری دوره‌ای `VACUUM INTO` و پیش‌نسخه امن پیش از بازگردانی.
- **سفارشی‌سازی ظاهر و تم**: حالت روشن و تاریک مستقل، ۹ تم آماده، انتخاب رنگ اصلی (`Primary`)، رنگ خنثی (`Neutral`) و تغییر داینامیک گردی لبه‌ها (`Radius`).
- **جستجوی سریع سراسری**: دسترسی فوری با میانبر `Ctrl + K` (یا `Cmd + K` در مک) در تمام صفحات.

---

## نصب و بروزرسانی (کاربران)

آخرین نسخه نصاب متناسب با سیستم‌عامل خود را از بخش **Releases** گیت‌هاب دانلود کنید:

| سیستم‌عامل | فایل نصب | توضیحات |
| :--- | :--- | :--- |
| **ویندوز (۱۰ و ۱۱)** | `Dokkan_*_x64-setup.exe` یا `*.msi` | نصب آسان بدون نیاز به اینترنت |
| **مک (macOS 11+)** | `Dokkan_*_universal.dmg` | نسخه یونیورسال (پشتیبانی کامل از Apple Silicon و Intel) |
| **لینوکس** | `.deb` / `.AppImage` | قابل ساخت مستقیم از سورس با `pnpm run tauri:build` |

> **بروزرسانی بدون از دست رفتن اطلاعات:**  
> تمام اطلاعات مغازه شما در یک فایل دیتابیس SQLite داخل پوشه داده‌های سیستم‌عامل (خارج از پوشه نصب برنامه) ذخیره می‌شود. هنگام نصب نسخه جدید روی نسخه قبلی، برنامه به‌صورت خودکار **بروزرسانی (In-Place Upgrade)** می‌شود و تمام کالاها، فاکتورها، مشتریان و تنظیمات شما حفظ می‌ماند.

---

## راه‌اندازی محیط توسعه

### پیش‌نیازها

- **Node.js** نسخه `24+` و **pnpm** نسخه `10+`
- **Rust** (نسخه `stable` به همراه `cargo` و `clippy`)
- پیش‌نیازهای سیستمی Tauri v2 (مطابق [راهنمای توسعه](./docs/DEVELOPMENT.md))

### دستورات اجرا و تست

```bash
# ۱. نصب وابستگی‌ها
pnpm install

# ۲. اجرای برنامه دسکتاپ در حالت توسعه
pnpm run tauri:dev

# ۳. بررسی کامل استانداردها، تایپ‌اسکریپت و تست‌های فرانت‌اند
pnpm run check

# ۴. بررسی کد و تست‌های یکپارچه‌سازی بک‌اند Rust
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml

# ۵. ساخت نسخه نهایی (بسته به سیستم‌عامل)
pnpm run tauri:build
```

---

## English Overview

**Dokkan (دکان)** is an offline-first, single-user, Persian-native (`RTL`) desktop shop management application built with **Tauri 2 (Rust)**, **Nuxt 4 (`ssr: false`)**, **Nuxt UI v4**, **Tailwind CSS v4**, and **SQLite (`rusqlite`)**.

### Architecture Highlights

- **Local-First Single-File SQLite**: Zero cloud dependency, atomic transactions, ordered schema migrations, and `VACUUM INTO` rotating backups.
- **Modular Monolith**: Strict separation across `domain/`, `application/`, `infrastructure/`, `services/`, and `commands/` in Rust, matched by feature-sliced components, composables, Zod schemas, and Pinia stores in `app/`.
- **Dual-Layer Input Validation**: Every payload is validated with strict Zod schemas (`app/schemas/`) on the frontend and domain validators (`src-tauri/src/domain/validation/`) on the backend.
- **Automated CI & Multi-Platform Releases**: GitHub Actions (`.github/workflows/release.yml`) runs i18n, architecture, TypeScript, Vitest, Clippy, and Cargo integration tests on Linux, and builds Windows (`.exe` / `.msi`) and universal macOS (`.dmg`) installers on release tags.

---

## مستندات

| سند | کاربرد |
| :--- | :--- |
| [AGENTS.md](./AGENTS.md) | قانون مهندسی دائمی پروژه و استانداردهای کدنویسی |
| [docs/SPECIFICATION.md](./docs/SPECIFICATION.md) | مشخصات محصول، اسکیما SQLite و جریان‌های کاری |
| [docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md) | معماری ماژولار، لایه‌ها و مرزهای IPC |
| [docs/DECISIONS.md](./docs/DECISIONS.md) | تصمیمات معماری (ADRs) |
| [docs/DESIGN-SYSTEM.md](./docs/DESIGN-SYSTEM.md) | سیستم طراحی، توکن‌های `--dk-*` و اصول رابط کاربری |
| [docs/I18N.md](./docs/I18N.md) | قرارداد تک‌زبانه فارسی (`RTL`) و اعتبارسنجی کلیدها |
| [docs/TESTING.md](./docs/TESTING.md) | استراتژی تست فرانت‌اند و SQLite |
| [docs/DEVELOPMENT.md](./docs/DEVELOPMENT.md) | راهنمای توسعه لینوکس و انتشار ویندوز و مک |
| [docs/modules/README.md](./docs/modules/README.md) | مرجع ماژول‌های فرانت‌اند و بک‌اند |
| [CONTRIBUTING.md](./CONTRIBUTING.md) | راهنمای مشارکت و چک‌لیست Pull Request |
| [SECURITY.md](./SECURITY.md) | سیاست امنیت و گزارش آسیب‌پذیری‌ها |
| [CHANGELOG.md](./CHANGELOG.md) | تاریخچه نسخه‌ها و تغییرات |

## لایسنس

این پروژه تحت مجوز [MIT License](./LICENSE) منتشر شده است.
