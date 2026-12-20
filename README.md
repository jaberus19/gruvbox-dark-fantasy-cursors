# grubox-dark-fantasy-cursors

> **ES:** Generador en Rust puro (sin dependencias externas) para compilar e instalar una suite de **4 temas de cursores X11** con estética *Dark Fantasy* (*Adeptus Mechanicus* y *Dark Lord*) adaptada a la paleta cálida **Gruvbox Dark** (`#2b211b`, `#ebdbb2`, `#c64600`) en Alpine Linux + XFCE.
>
> **EN:** Zero-dependency Rust generator that builds and installs a suite of **4 Dark Fantasy X11 cursor themes** (*Adeptus Mechanicus* and *Dark Lord*) tailored to the warm **Gruvbox Dark** palette (`#2b211b`, `#ebdbb2`, `#c64600`) for Alpine Linux + XFCE.

Historia completa / Full history: **[docs/PROCESO_CREATIVO.md](docs/PROCESO_CREATIVO.md)**

---

## Vista previa visual / Visual preview

### Fase 1 — 20 diseños base (5 estados × 4 temas) / Phase 1 — 20 base designs

![Referencia oficial base / Official base reference](docs/cursores/cursors2.jpeg)

### Fase 2 — Cursores de sistema y bordes / Phase 2 — System & edge resize cursors

| Sistema / System (`ns/ew/nwse/nesw-resize`, `zoom-in/out`, `not-allowed`) | Bordes / Edge resizes (`top/bottom/left/right_side`) |
| :---: | :---: |
| ![Cursores de sistema / System cursors](docs/cursores/cursors-system.jpeg) | ![Redimensionado de bordes / Edge resize cursors](docs/cursores/cursors-resizes.jpeg) |

---

## Qué incluye la suite / What's included

| Métrica / Metric | Fase 1 / Phase 1 (Base) | Fase 2 / Phase 2 (System & Edges) | Total |
| :--- | :---: | :---: | :---: |
| **Temas X11 / X11 themes** | 4 sets | 4 sets | **4 temas / themes** |
| **SVGs únicos / Unique SVGs** (`viewBox="0 0 64 64"`) | 20 (5 × 4) | 44 (11 × 4) | **64 SVGs** |
| **PNGs rasterizados / Rasterized PNGs** (`20..48 px`) | 160 PNGs | 352 PNGs | **512 PNGs** |
| **Binarios Xcursor / Xcursor binaries** | 20 | 44 | **64** |
| **Symlinks X11/GTK** | 112 (28 × 4) | 104 (26 × 4) | **216** (54 × 4) |

- **8 tamaños nativos / 8 native sizes**: `20`, `24`, `28`, `32`, `36`, `40`, `44`, `48 px`.
- **4 temas / 4 themes**:
  1. `Mechanicus-Wood-Amber` — *Adeptus Mechanicus* en madera oscura, latón/crema y ámbar tostado / dark wood, brass/cream & toasted amber.
  2. `DarkLord-Wood-Amber` — *Dark Lord / Dungeons* en madera oscura, crema y brasas ámbar / dark wood, cream & blazing amber.
  3. `DarkLord-Iron-Crimson` — *Grimdark Forge* en hierro oxidado oscuro, acero y rojo carmesí / dark iron, steel & crimson.
  4. `Mechanicus-Bronze-Emerald` — *Ancient Relic* en bronce envejecido, oro antiguo y plasma verde jade/esmeralda / aged bronze, antique gold & emerald plasma.
- **Cobertura / Coverage**: `left_ptr`, `watch`, `hand2`, `xterm`, `fleur`, `ns-resize`, `ew-resize`, `nwse-resize`, `nesw-resize`, `zoom-in`, `zoom-out`, `not-allowed`, `bottom_side`, `top_side`, `left_side`, `right_side` y sus alias X11/GTK / plus standard X11/GTK aliases (`default`, `pointer`, `text`, `move`, `grab`, `grabbing`, `sb_h_double_arrow`, `sb_v_double_arrow`, `s-resize`, `n-resize`, `w-resize`, `e-resize`, `no-drop`, etc.).

---

## Paletas de color exactas / Exact color palettes

| Tema / Theme | Base / Sombra (Base / Shadow) | Contorno / Metal (Outline / Metal) | Acento Principal (Primary Accent) | Acento Brillante (Bright Accent) |
| :--- | :--- | :--- | :--- | :--- |
| **Mechanicus-Wood-Amber** | `#2b211b` | `#ebdbb2` / `#b58338` | `#c64600` | `#fabd2f` |
| **DarkLord-Wood-Amber** | `#2b211b` | `#ebdbb2` | `#c64600` | `#fabd2f` |
| **DarkLord-Iron-Crimson** | `#1a1614` | `#595553` / `#9c9894` / `#e3e0dc` | `#cc241d` | `#fb4934` |
| **Mechanicus-Bronze-Emerald** | `#1e1b16` | `#d79921` | `#8ec07c` | `#b8bb26` |

---

## Requisitos / Requirements

- **Rust** (`cargo`, `rustc`, edition 2021 — sin crates externos / zero external crates).
- **`rsvg-convert`** (`librsvg` en Alpine Linux / on Alpine Linux).
- **`xcursorgen`** (compilador nativo de cursores X11 / native X11 cursor compiler).

```sh
# Alpine Linux
doas apk add rust cargo librsvg xcursorgen
```

---

## Compilación e instalación / Build & install

### 1. Clonar / Clone

> **ES:** `src/main.rs` usa `$HOME/cursor-gen-gruvbox` como directorio de compilación (`build/`). Si clonas en otra ruta, ajusta `project_dir` en `main()`.
>
> **EN:** `src/main.rs` uses `$HOME/cursor-gen-gruvbox` as its build directory (`build/`). If you clone elsewhere, adjust `project_dir` in `main()`.

```sh
git clone https://github.com/jaberus19/grubox-dark-fantasy-cursors.git ~/cursor-gen-gruvbox
cd ~/cursor-gen-gruvbox
```

### 2. Usuario / User install (`~/.local/share/icons/`)

Genera los 64 SVGs, 512 PNGs y 64 binarios Xcursor en `build/` e instala los 4 sets en `~/.local/share/icons/` / Generates all 64 SVGs, 512 PNGs, and 64 Xcursor binaries under `build/` and installs all 4 sets into `~/.local/share/icons/`:

```sh
cargo build --release
./target/release/cursor-gen-gruvbox
```

Activar en XFCE / Enable in XFCE:

```sh
xfconf-query -c xsettings -p /Gtk/CursorThemeName -s "DarkLord-Wood-Amber"
xfconf-query -c xsettings -p /Gtk/CursorThemeSize -s 32
```

### 3. Global para LightDM / System-wide for LightDM (`/usr/share/icons/`)

Copia los 4 sets con permisos de lectura global y sin bit `setgid` / Copy all 4 sets with world-readable permissions and without the `setgid` bit:

```sh
doas cp -r \
  ~/.local/share/icons/Mechanicus-Wood-Amber \
  ~/.local/share/icons/DarkLord-Wood-Amber \
  ~/.local/share/icons/DarkLord-Iron-Crimson \
  ~/.local/share/icons/Mechanicus-Bronze-Emerald \
  /usr/share/icons/
doas chown -R root:root \
  /usr/share/icons/Mechanicus-Wood-Amber \
  /usr/share/icons/DarkLord-Wood-Amber \
  /usr/share/icons/DarkLord-Iron-Crimson \
  /usr/share/icons/Mechanicus-Bronze-Emerald
doas chmod -R a+rX,go-w,g-s \
  /usr/share/icons/Mechanicus-Wood-Amber \
  /usr/share/icons/DarkLord-Wood-Amber \
  /usr/share/icons/DarkLord-Iron-Crimson \
  /usr/share/icons/Mechanicus-Bronze-Emerald
```

En `/etc/lightdm/lightdm-gtk-greeter.conf` bajo `[greeter]`:

```ini
cursor-theme-name=DarkLord-Wood-Amber
cursor-theme-size=32
```

---

## Estructura / Structure

```text
grubox-dark-fantasy-cursors/
├── Cargo.toml                  # Sin dependencias externas / Zero dependencies
├── Cargo.lock
├── LICENSE                     # MIT (Juan Perdomo, 2026)
├── README.md                   # Guía bilingüe / Bilingual guide
├── src/
│   └── main.rs                 # Generador SVG → PNG → Xcursor (64 SVGs)
└── docs/
    ├── PROCESO_CREATIVO.md     # Historia y QA bilingüe / Creative process & QA
    └── cursores/               # PDFs y hojas de referencia / Source PDFs & sheets
        ├── Informe de Diseño y Especificaciones — Cursores Dark Fantasy Gruvbox.pdf
        ├── Informe Técnico y de Diseño — Cursores Dark Fantasy Gruvbox.pdf
        ├── cursors.jpeg
        ├── cursors2.jpeg
        ├── cursors-system.jpeg
        └── cursors-resizes.jpeg
```

---

## Hoja de ruta / Roadmap

- **ES:** Este proyecto se mantendrá activo: el plan es implementar todos los modelos presentados, además de seguir puliendo y expandiendo los cursores de cada set para cubrir por completo todas las necesidades del sistema.
- **EN:** This project is actively maintained: the plan is to implement all showcased models, and to keep polishing and expanding every set to cover all system cursor needs.

---

## Licencia / License

[MIT](LICENSE) — © 2026 Juan Perdomo.
