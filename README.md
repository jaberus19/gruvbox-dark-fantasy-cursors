# cursor-gen-gruvbox

> **English summary:** A zero-dependency Rust generator that builds a suite of **4 Dark Fantasy × Gruvbox Dark X11 cursor themes** (*Warhammer 40k Mechanicus* and *Dark Lord / Dungeons*) for Alpine Linux + XFCE. It produces **64 unique SVGs** (`viewBox="0 0 64 64"`), **512 rasterized PNGs** across 8 sizes (`20–48 px`), **64 Xcursor binaries**, and **216 verified X11/GTK symlinks** with zero fallback to Adwaita.

Generador en **Rust puro** (sin dependencias externas en `Cargo.toml`) para compilar e instalar una suite de **4 temas de cursores X11** con estética *Dark Fantasy* (Adeptus Mechanicus y Dark Lord) adaptada a la paleta cálida **Gruvbox Dark** (`#2b211b`, `#ebdbb2`, `#c64600`) en Alpine Linux + XFCE.

Para conocer la historia completa, las 8 iteraciones conceptuales, las decisiones de descarte y los hallazgos de QA, consulta **[docs/PROCESO_CREATIVO.md](docs/PROCESO_CREATIVO.md)**.

---

## Vista previa visual

### Fase 1 — 20 diseños base (5 estados × 4 temas)

![Referencia oficial base](docs/cursores/cursors2.jpeg)

### Fase 2 — Cursores de sistema y redimensionado de bordes

| Cursores de sistema (`ns/ew/nwse/nesw-resize`, `zoom-in/out`, `not-allowed`) | Redimensionado de bordes (`top/bottom/left/right_side`) |
| :---: | :---: |
| ![Cursores de sistema](docs/cursores/cursors-system.jpeg) | ![Redimensionado de bordes](docs/cursores/cursors-resizes.jpeg) |

---

## Qué incluye la suite

| Métrica | Fase 1 (Base) | Fase 2 (Sistema y Bordes) | Total Consolidado |
| :--- | :---: | :---: | :---: |
| **Temas X11** | 4 sets | 4 sets | **4 temas** |
| **Diseños SVG únicos** (`viewBox="0 0 64 64"`) | 20 (5 × 4) | 44 (11 × 4) | **64 SVGs únicos** |
| **PNGs rasterizados** (`20..48 px`) | 160 PNGs | 352 PNGs | **512 PNGs** |
| **Binarios Xcursor** | 20 binarios | 44 binarios | **64 binarios Xcur** |
| **Symlinks X11/GTK** | 112 (28 × 4) | 104 (26 × 4) | **216 symlinks** (54 × 4) |

- **8 tamaños nativos**: `20`, `24`, `28`, `32`, `36`, `40`, `44` y `48 px`.
- **4 temas incluidos**:
  1. `Mechanicus-Wood-Amber` — *Adeptus Mechanicus* en madera oscura, latón/crema y ámbar tostado.
  2. `DarkLord-Wood-Amber` — *Dark Lord / Dungeons* en madera oscura, crema y brasas ámbar.
  3. `DarkLord-Iron-Crimson` — *Grimdark Forge* en hierro oxidado oscuro, acero y rojo carmesí.
  4. `Mechanicus-Bronze-Emerald` — *Ancient Relic* en bronce envejecido, oro antiguo y plasma verde jade/esmeralda.
- **Cobertura completa de cursores** (16 piezas base por tema + 54 symlinks por tema): `left_ptr`, `watch`, `hand2`, `xterm`, `fleur`, `ns-resize`, `ew-resize`, `nwse-resize`, `nesw-resize`, `zoom-in`, `zoom-out`, `not-allowed`, `bottom_side`, `top_side`, `left_side`, `right_side` y sus alias estándar X11/GTK (`default`, `pointer`, `text`, `move`, `grab`, `grabbing`, `sb_h_double_arrow`, `sb_v_double_arrow`, `s-resize`, `n-resize`, `w-resize`, `e-resize`, `no-drop`, etc.).

---

## Paletas de color exactas

| Tema | Base / Sombra | Contorno / Metal | Acento Principal | Acento Brillante |
| :--- | :--- | :--- | :--- | :--- |
| **Mechanicus-Wood-Amber** | `#2b211b` (madera oscura) | `#ebdbb2` (crema) / `#b58338` (latón) | `#c64600` (ámbar tostado) | `#fabd2f` (dorado latón) |
| **DarkLord-Wood-Amber** | `#2b211b` (madera oscura) | `#ebdbb2` (crema) | `#c64600` (ámbar tostado) | `#fabd2f` (brasa dorada) |
| **DarkLord-Iron-Crimson** | `#1a1614` (hollín) | `#595553` (hierro oscuro) / `#9c9894` (acero claro) / `#e3e0dc` (filo) | `#cc241d` (carmesí profundo) | `#fb4934` (rojo vivo láser) |
| **Mechanicus-Bronze-Emerald** | `#1e1b16` (bronce oscuro) | `#d79921` (oro / bronce antiguo) | `#8ec07c` (verde jade) | `#b8bb26` (verde esmeralda) |

---

## Requisitos

- **Rust** (`cargo`, `rustc`, edición 2021 — sin crates externos).
- **`rsvg-convert`** (paquete `librsvg` en Alpine Linux).
- **`xcursorgen`** (compilador nativo de cursores X11).

En **Alpine Linux**:

```sh
doas apk add rust cargo librsvg xcursorgen
```

*(En otras distribuciones usa tu gestor de paquetes: `apt`, `pacman`, `dnf`, etc.)*

---

## Compilación e instalación

### 1. Clonar el repositorio

> **Nota:** `src/main.rs` utiliza `$HOME/cursor-gen-gruvbox` como directorio del proyecto (`build/`), así que conviene clonarlo en `~/cursor-gen-gruvbox`.

```sh
git clone https://github.com/jaberus19/cursor-gen-gruvbox.git ~/cursor-gen-gruvbox
cd ~/cursor-gen-gruvbox
```

### 2. Compilar e instalar a nivel de usuario (`~/.local/share/icons/`)

Al ejecutar el binario compilado, se generan los 64 SVGs, 512 PNGs y 64 binarios Xcursor en `build/`, y los 4 temas se instalan automáticamente en `~/.local/share/icons/`:

```sh
cargo build --release
./target/release/cursor-gen-gruvbox
```

Para activar uno en **XFCE**, abre *Configuración → Ratón y panel táctil → Tema* y elige cualquiera de los 4 sets (por ejemplo `DarkLord-Wood-Amber` a `32 px` o `38 px`), o vía terminal:

```sh
xfconf-query -c xsettings -p /Gtk/CursorThemeName -s "DarkLord-Wood-Amber"
xfconf-query -c xsettings -p /Gtk/CursorThemeSize -s 32
```

### 3. Instalación global (`/usr/share/icons/`) para LightDM

Para que `lightdm-gtk-greeter` también utilice los cursores en la pantalla de inicio de sesión, copia los 4 sets a `/usr/share/icons/` con permisos globales de lectura (quitando el bit `setgid` si estaba presente):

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

Luego en `/etc/lightdm/lightdm-gtk-greeter.conf` bajo `[greeter]`:

```ini
cursor-theme-name=DarkLord-Wood-Amber
cursor-theme-size=32
```

---

## Estructura del repositorio

```text
cursor-gen-gruvbox/
├── Cargo.toml                  # Sin dependencias externas
├── Cargo.lock
├── LICENSE                     # Licencia MIT (Juan Perdomo, 2026)
├── README.md
├── src/
│   └── main.rs                 # Generador SVG → PNG → Xcursor (64 funciones SVG)
└── docs/
    ├── PROCESO_CREATIVO.md     # Historia completa, 8 iteraciones, Fases 1-2 y QA
    └── cursores/               # Informes PDF y hojas de referencia originales
        ├── Informe de Diseño y Especificaciones — Cursores Dark Fantasy Gruvbox.pdf
        ├── Informe Técnico y de Diseño — Cursores Dark Fantasy Gruvbox.pdf
        ├── cursors.jpeg
        ├── cursors2.jpeg
        ├── cursors-system.jpeg
        └── cursors-resizes.jpeg
```

---

## Documentación adicional

- **[Proceso creativo y registro de QA](docs/PROCESO_CREATIVO.md)**
- Informes originales en PDF dentro de [`docs/cursores/`](docs/cursores/)

---

## Licencia

Distribuido bajo la licencia [MIT](LICENSE) — © 2026 Juan Perdomo.
