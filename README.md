# gruvbox-dark-fantasy-cursors

> **ES:** Generador en Rust puro (sin dependencias externas) para compilar e instalar una suite de **4 temas de cursores X11** con estética *Dark Fantasy* (*Adeptus Mechanicus* y *Dark Lord*) adaptada a la paleta cálida **Gruvbox Dark** (`#2b211b`, `#ebdbb2`, `#c64600`) en Alpine Linux + XFCE.
>
> **EN:** Zero-dependency Rust generator that builds and installs a suite of **4 Dark Fantasy X11 cursor themes** (*Adeptus Mechanicus* and *Dark Lord*) tailored to the warm **Gruvbox Dark** palette (`#2b211b`, `#ebdbb2`, `#c64600`) for Alpine Linux + XFCE.

Índice de documentación / Documentation index: **[docs/README.md](docs/README.md)** · Proceso creativo / Creative process: **[docs/PROCESO_CREATIVO.md](docs/PROCESO_CREATIVO.md)** · Diseños descartados / Discarded designs: **[docs/cursores/descartados/README.md](docs/cursores/descartados/README.md)**

---

## Vistas previas reales / Real rendered previews

Hojas de contacto generadas directamente desde los PNGs reales compilados (`build/<tema>/png/*_48.png`) sobre fondo oscuro y claro / Contact sheets generated directly from the real compiled PNGs (`build/<theme>/png/*_48.png`) over dark and light swatches:

| `Mechanicus-Wood-Amber` | `DarkLord-Wood-Amber` |
| :---: | :---: |
| ![Mechanicus-Wood-Amber real preview](docs/previews/Mechanicus-Wood-Amber.png) | ![DarkLord-Wood-Amber real preview](docs/previews/DarkLord-Wood-Amber.png) |

| `DarkLord-Iron-Crimson` | `Mechanicus-Bronze-Emerald` |
| :---: | :---: |
| ![DarkLord-Iron-Crimson real preview](docs/previews/DarkLord-Iron-Crimson.png) | ![Mechanicus-Bronze-Emerald real preview](docs/previews/Mechanicus-Bronze-Emerald.png) |

---

## Arte conceptual y láminas de referencia / Concept art & reference sheets

| Fase 1 — Base (20) | Fase 2 — Sistema / System | Fase 2 — Bordes / Edges |
| :---: | :---: | :---: |
| ![cursors2](docs/cursores/cursors2.jpeg) | ![cursors-system](docs/cursores/cursors-system.jpeg) | ![cursors-resizes](docs/cursores/cursors-resizes.jpeg) |

Para ver las 8 iteraciones previas y los diseños descartados (*Hollow Knight: The Nail*, *Albion: Cursed Gauntlet*, *Variante D: Cybernetic Plasma*), consulta **[docs/cursores/descartados/README.md](docs/cursores/descartados/README.md)**.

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
git clone git@github.com:jaberus19/gruvbox-dark-fantasy-cursors.git ~/cursor-gen-gruvbox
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

#### Guía genérica paso a paso (sin depender de `doas`/`sudo`) / Generic step-by-step guide

Ejecuta estos pasos con privilegios de administrador (`root`, `sudo`, `doas`, o pídele a tu agente que los adapte a tu distribución) / Run these steps with administrator privileges (`root`, `sudo`, `doas`, or ask your agent to adapt them to your distro):

1. **Copiar los temas al directorio global `/usr/share/icons/` / Copy themes to `/usr/share/icons/`**
   - *Por qué / Why:* LightDM se ejecuta como un usuario del sistema (`lightdm`) y no tiene acceso a `~/.local/share/icons/` dentro de tu carpeta personal.
   ```sh
   cp -r ~/.local/share/icons/<TEMA> /usr/share/icons/
   ```
2. **Asignar propietario `root:root` / Set owner to `root:root`**
   - *Por qué / Why:* Los recursos compartidos del sistema deben pertenecer a `root` por seguridad y coherencia.
   ```sh
   chown -R root:root /usr/share/icons/<TEMA>
   ```
3. **Ajustar permisos de lectura global y quitar `setgid` / Fix world-readable permissions and clear `setgid`**
   - *Por qué / Why:* `a+rX` permite que `lightdm` lea archivos y recorra directorios, `go-w` evita escritura por otros usuarios y `g-s` limpia el bit `setgid` heredado del directorio `home`.
   ```sh
   chmod -R a+rX,go-w,g-s /usr/share/icons/<TEMA>
   ```
4. **Configurar `/etc/lightdm/lightdm-gtk-greeter.conf` bajo `[greeter]` / Update the greeter config**
   - *Por qué / Why:* Indica al greeter qué tema de cursor y qué tamaño cargar antes de iniciar tu sesión.
   ```ini
   cursor-theme-name=DarkLord-Wood-Amber
   cursor-theme-size=32
   ```

#### Referencia real en Alpine Linux (con `doas`) / Real Alpine Linux reference (with `doas`)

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

---

## Estructura / Structure

```text
gruvbox-dark-fantasy-cursors/
├── Cargo.toml                  # Sin dependencias externas / Zero dependencies
├── Cargo.lock
├── LICENSE                     # MIT (Juan Perdomo, 2026)
├── README.md                   # Guía bilingüe / Bilingual guide
├── src/
│   └── main.rs                 # Generador SVG → PNG → Xcursor (64 SVGs)
└── docs/
    ├── README.md               # Índice de documentación / Docs index
    ├── PROCESO_CREATIVO.md     # Historia y QA bilingüe / Creative process & QA
    ├── previews/               # 4 hojas de contacto reales / Real rendered previews
    └── cursores/               # PDFs, referencias y diseños descartados
        ├── descartados/        # Iteraciones 1–8 y conceptos por expandir (16/set)
        ├── cursors.jpeg
        ├── cursors2.jpeg
        ├── cursors-system.jpeg
        └── cursors-resizes.jpeg
```

---

## Hoja de ruta / Roadmap

- **ES:** Este proyecto se mantendrá activo: el plan es implementar y expandir todos los modelos presentados y descartados hasta que cada set alcance los 16 cursores completos, además de seguir puliendo los existentes para cubrir todas las necesidades del sistema.
- **EN:** This project is actively maintained: the plan is to implement and expand all showcased and previously discarded models until every set reaches a full 16-cursor suite, while continuing to polish existing cursors for full system coverage.

---

## Licencia / License

[MIT](LICENSE) — © 2026 Juan Perdomo.
