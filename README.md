<div align="center">

<img src="assets/icons/app_logo.png" alt="OpenWorkshop Emblem" width="112" height="112" />

# OpenWorkshop

**A fast, cross-platform, offline-first native Rust desktop reader that opens user-supplied `.IDF` archive files from AutoData.**

[![CI](https://github.com/VIRUXE/openworkshop/actions/workflows/ci.yml/badge.svg)](https://github.com/VIRUXE/openworkshop/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/VIRUXE/openworkshop?include_prereleases&label=release&color=orange)](https://github.com/VIRUXE/openworkshop/releases)
![Rust](https://img.shields.io/badge/rust-edition%202024-DEA584?logo=rust&logoColor=white)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-1E64B8)
![Offline](https://img.shields.io/badge/mode-100%25%20offline%20%7C%20no%20VM%20%2F%20Wine-228B22)
[![License: Unlicense](https://img.shields.io/badge/license-Unlicense-blue.svg)](LICENSE)

<br />

<img src="docs/media/hero-banner.png" alt="OpenWorkshop Classic Light and Workshop Dark Showcase" width="100%" />

</div>

> [!WARNING]
> **Early Alpha Software**: OpenWorkshop is currently in **alpha**. Core navigation, technical data sheets, service schedules, repair times, timing procedures, known fixes, wiring/system documents, DTC lookup, and interactive diagrams work today, but some features, regional schedules, specialized diagnostic tables, and UI refinements are still incomplete or missing. Expect rough edges and breaking changes as development continues.

---

## Why OpenWorkshop?

Legacy automotive workshop reference software (`ADBCD.exe` and its legacy 32-bit DLL stack) was built for older 32-bit Windows environments and often requires virtual machines, Wine layers, or compatibility workarounds on modern 64-bit Windows, macOS, and Linux machines. **OpenWorkshop** is an independent, clean-room native Rust desktop application designed to open user-owned offline `.IDF` archive files from an existing **AutoData** installation on modern hardware with:

- **Direct AutoData `.IDF` Reading**: Point `F3 Set-up -> AutoData Directory` straight at your existing AutoData folder (containing `COMMON/`, `ENG/`, and `GRAPHICS/` `.IDF` files). Archives are read in place and read-only without unpacking or duplicating data.
- **No VMs, No Wine, No Legacy 32-bit DLLs**: A single self-contained native 64-bit executable for Windows, macOS, and Linux with zero external runtime dependencies.
- **Instant Cold Start (~1.5s)**: Indexes only container directory tables at launch and decodes individual XML, HTML, and BMP records on demand in memory.
- **Classic Light & Workshop Dark Themes**: Familiar high-contrast workshop chrome for bright shop monitors plus a low-glare dark palette, crisp HiDPI scaling (`1.0` Normal = `1.1x` workshop baseline), smooth pan/zoom diagrams, and `F11` borderless fullscreen.
- **Full Keyboard-Driven Workflow**: Complete `F1` through `F11`, `Ctrl+F10`, `Ctrl+F11`, `Ctrl+K`, `Enter`, and `Esc` navigation.

---

## Visual Tour

<table>
  <tr>
    <td width="50%" align="center">
      <b>4-Column Model Selection (Classic Light)</b><br />
      <img src="docs/media/model-select-light.png" alt="Model Selection Screen" />
    </td>
    <td width="50%" align="center">
      <b>2x10 Choose Data Category Grid (Classic Light)</b><br />
      <img src="docs/media/categories-light.png" alt="Choose Data Category Screen" />
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <b>Technical Data Sheet & Inline Notes (Workshop Dark)</b><br />
      <img src="docs/media/tech-data-dark.png" alt="Technical Data Sheet in Workshop Dark Mode" />
    </td>
    <td width="50%" align="center">
      <b>Service Illustrations & Zoom Viewer (Classic Light)</b><br />
      <img src="docs/media/service-illustrations.png" alt="Service Illustrations Gallery" />
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <b>Repair Times & Labour Estimator (Workshop Dark)</b><br />
      <img src="docs/media/repair-times-dark.png" alt="Repair Times Estimator in Workshop Dark Mode" />
    </td>
    <td width="50%" align="center">
      <b>Known Fixes & Technical Service Bulletins</b><br />
      <img src="docs/media/tsb-light.png" alt="Known Fixes and Bulletins Reader" />
    </td>
  </tr>
</table>

### Original 33-Icon Workshop Pack

Every toolbar tile, category icon, function-key glyph, and application emblem is newly created artwork bundled directly inside the OpenWorkshop binary (rendered in full color when a module exists for the active vehicle, and desaturated grayscale when unavailable).

<p align="center">
  <img src="docs/media/icon-showcase.png" alt="OpenWorkshop Original 33-Icon Pack" width="100%" />
</p>

---

## How Everything Works (Clean-Room Architecture & BYOD)

> [!IMPORTANT]
> **Nothing is bundled or redistributed from any proprietary product.**
> Like clean-room open-source engines such as ScummVM, OpenMW, OpenRCT2, or OpenTTD, **OpenWorkshop contains zero copyrighted automotive data, zero OEM repair procedures, zero vehicle diagrams, zero vendor executables, and zero original vendor icons.**

### Why Nothing Is "Stolen"

| Component | Source in This Repository |
|---|---|
| **Application Code** | 100% original Rust (`src/`), written from scratch using standard open-source crates (`eframe`, `egui`, `aes`, `blowfish`, `sha2`, `quick-xml`, `image`, `encoding_rs`, `rfd`, `directories`). |
| **Icons & Artwork** | 100% original 33-icon pack (`assets/icons/`), newly designed for OpenWorkshop. Zero vendor icon files are copied or shipped. |
| **Vehicle Data & Diagrams** | **Not included.** OpenWorkshop operates strictly in **Bring Your Own Data (BYOD)** mode: you supply your own locally installed AutoData `.IDF` files via the `AutoData Directory` setting. |
| **Automated Tests & CI** | Portable unit tests (`cargo test`) generate tiny synthetic in-memory `.IDF` fixtures (`Example Motors Roadster`) with zero third-party data. |

*Disclaimer: OpenWorkshop is an independent, unofficial open-source project and is not affiliated with, endorsed by, or sponsored by Autodata Limited. All trademarks and user-supplied data files belong to their respective owners.*

### On-Demand Read-Only `.IDF` Pipeline

OpenWorkshop opens your configured **AutoData Directory** strictly **read-only**. It never modifies existing files and never unpacks archives to disk:

```mermaid
flowchart LR
    A["User's Local AutoData Directory<br/>COMMON/ | ENG/ | GRAPHICS/ (.IDF)"] --> B["1. Directory Indexer<br/>Reads header + key table only<br/>(Startup ~1.5s)"]
    B --> C["2. Random-Access Layer<br/>*safenet AES-128-ECB mask<br/>or direct passthrough"]
    C --> D["3. Per-Record Cipher<br/>Independent Blowfish-CBC<br/>+ partial-block tail"]
    D --> E["4. Stream Decompressor<br/>LSB-first variable-width LZW<br/>(LZ) or raw passthrough (NC)"]
    E --> F["5. In-Memory Parsers<br/>Windows-1252 XML / HTML<br/>& 31-byte BMP Hotspot Trailers"]
    F --> G["6. Native GPU UI<br/>egui / eframe<br/>Windows | macOS | Linux"]
```

1. **Startup**: Reads `COMMON/MIDS.IDF` to build the `Year -> Manufacturer -> Model -> Engine` browser, loads `ENG/SCRIPT.IDF` + `ENG/CDSCRSTR.IDF` + `ENG/SGNOTES.IDF` + `ENG/GENERAL.IDF` + `ENG/EOBD2.IDF` + `ENG/DTC.IDF`, and indexes only the directory tables of `MIDLINKS.IDF`, data containers, and graphics `.IDF` containers.
2. **Vehicle Preview & Selection**: Selecting an engine seeks straight to its single chunk inside `COMMON/MIDLINKS.IDF` (~0.2 ms) to illuminate available module tiles and load its Type=2 Service Illustrations and direct wiring links.
3. **Interactive Diagrams & Hotspots**: Opening a diagram reads the single BMP chunk from the winning graphics container, decodes the image, and parses any embedded 31-byte binary callout hotspot trailer directly off the tail of the BMP alongside on-demand component legends from the referencing XML document and `WDCOLHOT` wire colours.
4. **No File Handles Held Idle**: Containers are queried on demand and closed immediately after reading, keeping memory and OS handle usage minimal.

---

## Cross-Platform Native Architecture

OpenWorkshop is written in portable Rust with zero Windows-only UI or file-system lock-in and is continuously verified by GitHub Actions across **Windows**, **macOS**, and **Linux**:

| Subsystem | Cross-Platform Crate / Strategy | Windows | macOS | Linux |
|---|---|---|---|---|
| **GPU UI & Windowing** | `eframe 0.38` / `egui 0.38` (OpenGL/Glow + winit) | Native Win32 | Native Cocoa | Native X11 / Wayland |
| **File & Folder Pickers** | `rfd 0.18` | IFileDialog | NSOpenPanel / NSSavePanel | GTK3 / XDG Desktop Portal |
| **Config Persistence** | `directories 6` (`openworkshop/config.json`) | `%APPDATA%\openworkshop\openworkshop\config\` | `~/Library/Application Support/dev.openworkshop.openworkshop/` | `~/.config/openworkshop/` |
| **Archive Path Lookup** | Case-insensitive `COMMON/` / `ENG/` / `GRAPHICS/` resolver | Case-insensitive NTFS | Handles case-sensitive APFS | Handles case-sensitive ext4/btrfs |
| **Crypto, LZW & Parsing** | Pure Rust (`aes`, `blowfish`, `sha2`, `quick-xml`, `image`) | Zero native DLLs | Zero native dylibs | Zero extra data libs |

---

## Features & Alpha Status

### Implemented Today
- **Model Selection (`F4`) & Vehicle Type Filter (`F8`)**: 4-column `Year | Manufacturer | Model range | Engine` filter, live search filters, bottom 4-column `Engine code | Power | Tuned for | Year` variant table, and `F8` class filtering (Cars, Vans, Trucks/HGV, Tractors, Hybrid/EV/Gas).
- **20-Module Category Grid & Quick-Access Top Toolbar**: Dynamic Timing icon/label switching (`Timing belts`, `Timing chains`, `Timing gears`) and live availability counts.
- **Technical Data & Wheel Alignment**: Collapsible yellow-arrow accordion sections (`Complete data list`), right-aligned units & colons, live filter bar, inline clickable `TDNOTES` warning triangles, Torque & Fluid summary sub-tabs, and Markdown sheet export.
- **Service Schedules & Indicator Reset**: `SGINT` intervals joined live with `CDSCRSTR` descriptions, 7-phase `SGOPS` workshop checklists, `SGNOTES` `+charge` footnotes, Service Indicator reset docs (`SI`), and summary sheets (`SGSUM`).
- **Repair Times & Labour Estimator**: Searchable `RT` & `RTINCJOB` labour tables with multi-job checkboxes, configurable currency/hourly rate, and live totalizer.
- **Tyre Pressures & TPMS**: Rim/tyre size tables (normal & laden front/rear pressures) plus linked `TPMS` procedures.
- **Timing Belts / Chains / Gears**: Structured `TB` procedures with replacement interval guides, engine-damage warnings, special tools, precautions, timing-mark badges, and expandable full source view.
- **Document Readers**: Known Fixes & Bulletins (`TSB` with filter chips & parts table), Engine Management (`EM`/`EMTS`/`EMGEN`/`SL`/`PO`), ABS, Air Conditioning (`AC` + `DIAPRESS`), Airbags (`SRS`/`SD`), EPB & Battery (`EPB`/`BD`), Key Programming (`KP`), Guided Diagnostics (`GUIDEDDIAG`), Component Locations (`ECL`), and Wiring Diagrams (`WD` + direct multi-page `WD*` links).
- **Service Illustrations & Zoom Graphic Viewer**: Filter-checkbox gallery, smooth scroll-wheel zoom, click-drag pan, interactive hotspot callout overlays, document-scoped callout legends, wire colour reference, and PNG export.
- **Global DTC Browser (`F2`)**: Search OBD-II & manufacturer fault codes with clickable cross-referenced vehicle documents and inline DTC popups anywhere in technical text.
- **Global Reference Banks (`Ctrl+F10` / `Ctrl+F11`) & Help (`F1`)**: DIN 72552 Wiring Help (`WDCDHLP`), searchable Abbreviations, Wire Colour Key (`WDCOLKEY`), Warning Symbols (`WLS`), AC Pressure Diagnosis (`DIAPRESS`), Alignment Notes (`WANOTES`), and EV/Hybrid/Gas Safety Warnings.

### Alpha Caveats / Still In Progress
- **AutoData Version Keys**: Each AutoData release encrypts its `.IDF` files with a release-specific 20-byte SHA-1 Blowfish key. Built-in keys currently cover **AutoData 3.45 (`CDA3.44` / `VersionNo 9.200`)** and **AutoData 3.41 PT-PT (`CDA3.38` / `VersionNo 8.500`)**; other releases (such as 3.40 or other regional variants) require entering their archive passphrase or 40-char SHA-1 hex key under `F3 Set-up -> Archive Key` (or setting `AUTODATA_KEY`).
- Some secondary `.IDF` auxiliary files (e.g. `AUXBLT`, `CTH`, `DEGAT`, `VINEXP`, `TECDOC`/`FAS` cross-references, `RTRELJOB` related jobs) are not yet wired into dedicated UI views.
- Regional service schedule selectors (e.g. `SGGB`, `SGGER`, `SGAUS`) currently merge into the vehicle's schedule list rather than exposing a country/market selector.
- Complex multi-column HTML/XML tables and certain embedded schematic footnote symbols may still have occasional formatting quirks.
- Printing support currently exports clean Markdown sheets and PNG diagrams rather than invoking a direct OS print dialog.

---

## Keyboard Shortcuts

| Shortcut | Action |
|---|---|
| `F1` | Context-sensitive Help & EV / Hybrid / Gas Safety Notices |
| `F2` | Global Diagnostic Trouble Code (DTC) Browser |
| `F3` | Set-up (AutoData Directory, Theme, UI Scale, Fullscreen, Labour Rate) |
| `F4` | Return to 4-column Model Selection |
| `F5` / `Ctrl+K` | Quick Search by engine code, make/model, displacement, or MID |
| `F6` | Last 20x Recently Viewed Vehicles |
| `F8` | Vehicle Type Filter (Cars / Vans / Trucks / Tractors / EV-Hybrid) |
| `F9` | Catalog Coverage Statistics & Active Directory Info |
| `F11` | Toggle Borderless Fullscreen |
| `Ctrl+F10` | Electrical & Wiring Reference (DIN 72552, Abbreviations, Wire Colours) |
| `Ctrl+F11` | Warning Symbols (`WLS`), AC Pressure (`DIAPRESS`), Alignment Notes (`WANOTES`) |
| `Enter` / `Esc` | Confirm highlighted vehicle / close modal or navigate back |

---

## Download or Build From Source

### Prebuilt Alpha Binaries
Download the latest prebuilt archive for **Windows x86_64**, **Linux x86_64**, **macOS Apple Silicon**, or **macOS Intel** from **[GitHub Releases](https://github.com/VIRUXE/openworkshop/releases)**, extract it, and run `openworkshop` (`openworkshop.exe` on Windows).

### Building From Source

Requires **Rust 1.85+** (edition 2024).

### Linux Prerequisites (Debian / Ubuntu)
```bash
sudo apt-get update
sudo apt-get install -y \
  libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libxkbcommon-dev libssl-dev pkg-config
```

### Build & Run (Windows / macOS / Linux)
```bash
git clone https://github.com/VIRUXE/openworkshop.git
cd openworkshop
cargo build --release
```

Run the compiled binary (`target/release/openworkshop` or `target\release\openworkshop.exe`):

```bash
# Launch and pick your AutoData Directory in F3 Set-up:
./target/release/openworkshop

# Or specify the directory and optional options via CLI:
./target/release/openworkshop --autodata-dir /path/to/ADCDA2 --theme dark
```

### Configuration & CLI Options

OpenWorkshop resolves your **AutoData Directory** in the following priority order:
1. CLI flag: `--autodata-dir <path>`
2. Environment variable: `AUTODATA_DIR=<path>`
3. Saved config (`F3 Set-up`): `autodata_dir` inside `config.json`
4. Automatic detection in nearby `ADCDA2/` folders (and standard install paths on Windows)

Additional environment & CLI options:
- `AUTODATA_KEY=<passphrase-or-40-hex-sha1>`: Supply an archive key for other AutoData releases (can also be entered in `F3 Set-up -> Archive Key`)
- `--theme light|dark`: Launch directly in Classic Light or Workshop Dark theme
- `--windowed`: Start in a regular 1360x840 window instead of maximized
- `--open-mid <MID>` and `--open-cat <td|wa|tp|rt|sg|tb|tsb|serviceill|wd|...>`: Jump directly to a vehicle and module on launch

### Running Tests

```bash
# Portable unit & synthetic .IDF tests (runs everywhere, no external data needed):
cargo test --release

# Full end-to-end verification against your local AutoData Directory:
AUTODATA_DIR=/path/to/ADCDA2 cargo test --release -- --ignored --nocapture
```

---

## License

Released into the public domain under **[The Unlicense](LICENSE)**.
