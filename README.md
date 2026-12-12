# bs-cal
Bikram Sambat Calender Tool

```text
                                                    
▄▄▄▄▄▄▄    ▄▄▄▄▄▄▄        ▄▄▄▄▄▄▄   ▄▄▄▄   ▄▄▄      
███▀▀███▄ █████▀▀▀       ███▀▀▀▀▀ ▄██▀▀██▄ ███      
███▄▄███▀  ▀████▄        ███      ███  ███ ███      
███  ███▄    ▀████ ▀▀▀▀▀ ███      ███▀▀███ ███      
████████▀ ███████▀       ▀███████ ███  ███ ████████ 
                                                    
                                                    
===================================================================
  Bikram Sambat (B.S.) <-> Gregorian (A.D.) Engine | Rust + WASM
===================================================================
```

A zero-dependency-bloat **Bikram Sambat (1970–2100 B.S.)** calendar engine, terminal CLI, and Shadow DOM Web Component (`<bs-calendar>`) compiled from a single Rust codebase to both native binaries and WebAssembly.

---

## 01. Ideation & Design Goals

Most Nepali calendar tools rely on heavy JavaScript date libraries, external API calls, or brittle DOM scraping. This project started as a fast Python lookup script and was ported to **Rust** to satisfy four core constraints:

1. **Single Source of Truth:** One static `[[u8; 12]; 131]` month-length table compiled directly into the binary—zero runtime JSON fetching or heap allocations for calendar lookups.
2. **Dual Target (Native + Browser):** Run natively as an instant Windows/Linux terminal utility (`bs-cal`) and compile cleanly to `wasm32-unknown-unknown` for client-side web apps.
3. **Drop-In Web Portability:** Encapsulate the web UI inside a **Shadow DOM Web Component** (`<bs-calendar>`) using CSS Container Queries (`cqw`) so it scales proportionally anywhere without CSS collisions.
4. **Terminal-First Aesthetics:** Mirror classic UNIX `cal` grid formatting in the terminal and Neo-Brutalist HUD styling on the web.

---

## 02. System Architecture

```text
                   +-----------------------------------+
                   |     Static Lookup Table (Rust)    |
                   |   YEAR_DATA: [[u8; 12]; 131]      |
                   |   Anchor: 1970-01-01 BS =         |
                   |           1913-04-13 AD           |
                   +-----------------+-----------------+
                                     |
                                     v
                   +-----------------------------------+
                   |        Core Engine (lib.rs)       |
                   |  - bs_to_ad() / ad_to_bs()        |
                   |  - add_days_to_bs()               |
                   |  - bs_cal() / get_month_grid()    |
                   +--------+-----------------+--------+
                            |                 |
          [Native Target]   |                 |   [wasm32 Target]
                            v                 v
             +-------------------+       +-------------------+
             |  CLI Binary       |       |  wasm-bindgen     |
             |  (src/main.rs)    |       |  (wasm_api mod)   |
             +---------+---------+       +---------+---------+
                       |                           |
                       v                           v
             +-------------------+       +-------------------+
             |  bs-cal.exe / ELF |       |  pkg/bs_cal.wasm  |
             |  ANSI Terminal UI |       |  <bs-calendar>    |
             +-------------------+       +-------------------+
```

### Repository Structure

```text
bs-cal/
├── Cargo.toml          # Dual rlib + cdylib crate config & size optimizations
├── src/
│   ├── lib.rs          # Shared B.S./A.D. math, CLI formatter & #[wasm_bindgen] exports
│   └── main.rs         # Native CLI argument parser & system-clock integration
├── pkg/                # Generated wasm-pack output (.wasm, .js, .d.ts)
├── bs-calendar.js      # Responsive Shadow DOM <bs-calendar> Web Component
└── index.html          # Standalone preview & portfolio HUD integration
```

---

## 03. Build Commands

### Prerequisites
* **Rust Toolchain:** `rustup` with `cargo`
* **WASM Packager:** [`wasm-pack`](https://github.io) (`cargo install wasm-pack`)

### 1. Build Native CLI (`Windows / Linux / macOS`)

```bash
# Development check
cargo check

# Optimized release binary (outputs to target/release/bs-cal.exe)
cargo build --release
```

### 2. Build WebAssembly Package (`wasm32`)

```bash
# Compiles Rust core to ES module + .wasm binary inside ./pkg/
wasm-pack build --target web
```

### 3. Serve Locally for Web Testing

Browsers block `.wasm` imports over `file://`. Serve the root directory over HTTP:

```bash
python -m http.server 8080
# Open http://localhost:8080
```

---

## 04. CLI Usage (`bs-cal`)

```text
$ bs-cal
    Mangsir 2083
Su Mo Tu We Th Fr Sa
       1  2  3  4  5
 6  7  8  9 10 11 12
13 14 15 16 17 18 19
20 21 22 23 24 25 [26]
27 28 29
```

| Command | Description | Example |
| :--- | :--- | :--- |
| `bs-cal` | Print current B.S. month with today highlighted | `bs-cal` |
| `bs-cal <year> <month>` | Print calendar grid for a specific B.S. month | `bs-cal 2083 8` |
| `bs-cal bs2ad <YYYY-MM-DD>` | Convert Bikram Sambat date to Gregorian (A.D.) | `bs-cal bs2ad 2083-08-26` |
| `bs-cal ad2bs <YYYY-MM-DD>` | Convert Gregorian (A.D.) date to Bikram Sambat | `bs-cal ad2bs 1972-01-09` |
| `bs-cal add <YYYY-MM-DD> <days>` | Add or subtract days from a B.S. date | `bs-cal add 2083-08-26 -45` |

---

## 05. Web Component Usage (`<bs-calendar>`)

### Drop-In HTML Embed

```html
<!-- 1. Place the tag anywhere in your markup -->
<bs-calendar id="my-cal" year="2083" month="8"></bs-calendar>

<!-- 2. Load the Web Component module -->
<script type="module" src="./bs-calendar.js"></script>
<script type="module">
  document.getElementById("my-cal").addEventListener("date-select", (e) => {
    // e.detail => { bs: "2083-08-26", ad: "2026-12-12", weekday: "Saturday", ... }
    console.log("Selected:", e.detail);
  });
</script>
```

### Interactive Features
* **Month Navigation:** Click `<` / `>` buttons to step backward or forward across months and years.
* **Quick Month/Year Jump:** Click the header title (e.g., `Mangsir 2083`), type `8-2083` or `2083-8`, and press **Enter**.
* **Proportional Scaling:** Resize using standard CSS `width` (powered by CSS Container Queries `cqw`).

### Theming via CSS Custom Properties

```css
bs-calendar.dark-hud {
  width: 300px;
  --bs-font: "JetBrains Mono", monospace;
  --bs-bg: #0f172a;
  --bs-border: #334155;
  --bs-text: #f8fafc;
  --bs-muted: #94a3b8;
  --bs-btn-bg: #1e293b;
  --bs-btn-hover: #334155;
  --bs-cell-bg: #111827;
  --bs-cell-border: #1f2937;
  --bs-cell-hover: #1e293b;
  --bs-today-bg: #3b82f6;
  --bs-today-text: #ffffff;
  --bs-selected-bg: #1e3a8a;
  --bs-selected-text: #ffffff;
  --bs-sat: #f87171;
}
```

---

## 06. Direct JavaScript / WASM API

If you want to consume the Rust engine directly without the UI component:

```javascript
import init, {
  wasm_today_bs,
  wasm_bs_to_ad,
  wasm_ad_to_bs,
  wasm_add_days_to_bs,
  wasm_get_month_grid,
} from "./pkg/bs_cal.js";

await init();

const today = wasm_today_bs();                  // Current B.S. date from browser clock
const ad    = wasm_bs_to_ad(2083, 8, 26);       // B.S. -> A.D.
const bs    = wasm_ad_to_bs(2026, 12, 12);      // A.D. -> B.S.
const next  = wasm_add_days_to_bs(2083, 8, 26, 30); // Offset by +30 days
const grid  = wasm_get_month_grid(2083, 8);     // Full month cell array for custom UIs
```

---

## 07. Supported Range & Accuracy

* **Calendar Span:** `1970-01-01 B.S.` (`1913-04-13 A.D.`) through `2100-12-30 B.S.` (`2044-04-13 A.D.`).
* **Binary Footprint:** ~75 KB `.wasm` (gzipped).

---

## 08. Screeshots

* <img src="./screenshots/chrome_q1jjGKrLwR.webp" width=300> <img src="./screenshots/chrome_oaLHFPUJPS.webp" width=300>
* <img src="./screenshots/WindowsTerminal_4DDcUT7osD.webp" width=600>
* <img src="./screenshots/chrome_EYtFC4qUGi.webp" width=800>