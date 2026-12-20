# Proceso Creativo y Registro de QA / Creative Process & QA Log

> **ES:** Reconstrucción de la evolución visual, técnica y de control de calidad de **gruvbox-dark-fantasy-cursors** a partir de los documentos originales en [`docs/cursores/`](cursores/).
>
> **EN:** Reconstruction of the visual, technical, and QA evolution of **gruvbox-dark-fantasy-cursors** from the original source reports in [`docs/cursores/`](cursores/).

Fuentes originales / Source reports:
- [`Informe de Diseño y Especificaciones — Cursores Dark Fantasy Gruvbox.pdf`](cursores/Informe%20de%20Dise%C3%B1o%20y%20Especificaciones%20%E2%80%94%20Cursores%20Dark%20Fantasy%20Gruvbox.pdf)
- [`Informe Técnico y de Diseño — Cursores Dark Fantasy Gruvbox.pdf`](cursores/Informe%20T%C3%A9cnico%20y%20de%20Dise%C3%B1o%20%E2%80%94%20Cursores%20Dark%20Fantasy%20Gruvbox.pdf)

---

## 1. Objetivo / Goal

- **ES:** Reemplazar los cursores genéricos en **Alpine Linux + XFCE (X11)** por 4 sets de fantasía oscura acordes con **Gruvbox Dark** (`#2b211b`, `#ebdbb2`, `#c64600`), ligeros y compilados en Rust puro (`rsvg-convert` + `xcursorgen`).
- **EN:** Replace generic desktop cursors on **Alpine Linux + XFCE (X11)** with 4 Dark Fantasy sets matching **Gruvbox Dark** (`#2b211b`, `#ebdbb2`, `#c64600`), lightweight and built in pure Rust (`rsvg-convert` + `xcursorgen`).

---

## 2. Las 8 iteraciones previas / The 8 Prior Iterations

| # | Enfoque / Approach | Español (ES) | English (EN) |
| :---: | :--- | :--- | :--- |
| **1** | Ilustración pesada / Heavy illustration | 4 conceptos pictóricos (*Hollow Knight*, *Warhammer Servo-Skull*, *Albion*, *Dark Lord*). Demasiado recargados para un cursor Linux. | 4 richly shaded concepts (*Hollow Knight*, *Warhammer Servo-Skull*, *Albion*, *Dark Lord*). Too detailed/heavy for a Linux cursor. |
| **2** | Vector plano / Flat vector | Menos capas, bordes gruesos y colores sólidos. Mejor legibilidad, pero seguía pareciendo un dibujo ilustrado. | Fewer layers, thick outlines, solid fills. Better readability, but still felt like an illustration rather than a system icon. |
| **3** | Line-art 2D / Pure 2D outline | Contorno puro en cuadrícula `32×32 px` (*Pointer*, *Busy*, *Link*, *Text*). Estructura correcta, aunque algo genérica. | Pure outline on a `32×32 px` grid (*Pointer*, *Busy*, *Link*, *Text*). Right structure, though still slightly generic. |
| **4** | Blueprint técnico / Technical blueprint | Ejes a 45°, anclajes vectoriales y marcas de hotspot. Dio identidad y profundidad sin perder minimalismo. | 45° axes, vector anchors, and hotspot markers. Added identity and depth while staying minimal. |
| **5** | Selección y descarte / Selection & discard | Se **descartaron** *Hollow Knight* y *Albion Online*. Quedaron **Warhammer** y **Dark Lord** en formato dual (técnico + contorno). | **Discarded** *Hollow Knight* and *Albion Online*. Kept **Warhammer** and **Dark Lord** in dual view (technical + outline). |
| **6** | Unicolor cálido / Warm monochrome | Line-art crema sobre `#2b211b`. Buena armonía con la terminal, pero la línea sola se sentía «muerta». | Cream line-art on `#2b211b`. Harmonized with the terminal, but plain outlines felt too lifeless. |
| **7** | Paletas y acentos / Palettes & accents | Micro-acentos focales (ojos, gemas, remaches, grietas) en 4 variantes: A (*Wood & Amber*), B (*Iron & Crimson*), C (*Bronze & Emerald*) y D (*Cybernetic Plasma*, descartada). | Focal micro-accents (eyes, gems, rivets, cracks) across 4 variants: A (*Wood & Amber*), B (*Iron & Crimson*), C (*Bronze & Emerald*), and D (*Cybernetic Plasma*, discarded). |
| **8** | Referencia oficial / Official sheet | Selección final: Opción A completa, Opción B solo Dark Lord y Opción C solo Mechanicus ([`cursors.jpeg`](cursores/cursors.jpeg), [`cursors2.jpeg`](cursores/cursors2.jpeg)). | Final selection: full Option A, Option B (Dark Lord only), and Option C (Mechanicus only) ([`cursors.jpeg`](cursores/cursors.jpeg), [`cursors2.jpeg`](cursores/cursors2.jpeg)). |

![Hoja final de referencia inicial / Final initial reference sheet](cursores/cursors.jpeg)

---

## 3. Fase 1 — 20 diseños base / Phase 1 — 20 Base Designs

- **ES:** `src/main.rs` genera 20 funciones SVG independientes (`viewBox="0 0 64 64"`, 5 por tema) a partir de [`cursors2.jpeg`](cursores/cursors2.jpeg), compiladas en 8 tamaños (`20..48 px`), 160 PNGs y 112 symlinks (28 por tema).
- **EN:** `src/main.rs` emits 20 independent SVG functions (`viewBox="0 0 64 64"`, 5 per theme) from [`cursors2.jpeg`](cursores/cursors2.jpeg), built across 8 sizes (`20..48 px`), 160 PNGs, and 112 symlinks (28 per theme).

| Tema / Theme | `left_ptr` | `watch` | `hand2` | `xterm` | `fleur` |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Mechanicus-Wood-Amber** | Servo-Skull + engranaje / gear | Engranaje + reactor ámbar / gear + amber reactor | Retícula láser / laser reticle | Viga I-beam / riveted I-beam | Cruz astrolabio / astrolabe cross |
| **DarkLord-Wood-Amber** | Yelmo cornudo + espada / horned helm + sword | Corona de 5 púas + llamas / spiked crown + flames | Espada bastarda / bastard sword | Pilar gótico + runa / gothic pillar + rune | Cruz alabarda + fuego / halberd cross + fire |
| **DarkLord-Iron-Crimson** | Yelmo angular + espada dentada / angular helm + jagged blade | Sello rúnico de 8 púas / 8-spike runic seal | Daga serrada / serrated dagger | Columna con grieta carmesí / column + crimson crack | Shuriken de 4 hojas + rubí / 4-blade shuriken + ruby |
| **Mechanicus-Bronze-Emerald** | Servo-Skull bronce + plasma / bronze skull + plasma | Bobina de 3 arcos / 3-arc plasma coil | Ocular hexagonal / hex ocular | Tubo de vacío / vacuum tube | Cruz de circuitos / circuit cross |

**Hotspots (`0..S-1`):**
- `left_ptr`: `round(2.5 * S / 32.0)` → `(2,2)` @ `20px`, `(3,3)` @ `32px`, `(4,4)` @ `48px`.
- `hand2` (DarkLord): `round(3.0 * S / 32.0)` → `(2,2)` @ `20px`, `(3,3)` @ `32px`, `(5,5)` @ `48px`.
- Resto / Others: `(S/2, S/2)`.

---

## 4. Fase 2 — 44 diseños de sistema y bordes / Phase 2 — 44 System & Edge Designs

- **ES:** Para eliminar el *fallback* a la flecha negra de Adwaita en bordes, esquinas y zoom de Firefox, se añadieron 11 piezas × 4 temas = 44 SVGs desde [`cursors-system.jpeg`](cursores/cursors-system.jpeg) y [`cursors-resizes.jpeg`](cursores/cursors-resizes.jpeg) sin tocar los 20 base. Total: **64 SVGs, 512 PNGs, 64 binarios Xcur y 216 symlinks**.
- **EN:** To eliminate Adwaita black-arrow fallbacks on window edges, corners, and Firefox zoom, 11 new cursors × 4 themes = 44 SVGs were added from [`cursors-system.jpeg`](cursores/cursors-system.jpeg) and [`cursors-resizes.jpeg`](cursores/cursors-resizes.jpeg) while keeping all 20 base SVGs byte-for-byte intact. Total: **64 SVGs, 512 PNGs, 64 Xcur binaries, and 216 symlinks**.

Piezas / Added cursors: `ns-resize`, `ew-resize`, `nwse-resize`, `nesw-resize`, `zoom-in`, `zoom-out`, `not-allowed`, `bottom_side`, `top_side`, `left_side`, `right_side`.

---

## 5. QA y correcciones visuales / QA Findings & Visual Fixes

1. **`DarkLord-Iron-Crimson/fleur` (shuriken)**
   - **ES:** Se añadieron aristas especulares aceradas (`#f5f2ee`) para reforzar el contraste sobre fondo oscuro.
   - **EN:** Added bright steel specular edges (`#f5f2ee`) to sharpen contrast on dark backgrounds.
2. **`Mechanicus-Bronze-Emerald/watch` (arcos / arcs)**
   - **ES:** Se amplió la amplitud angular de los 3 arcos de bronce alrededor del núcleo.
   - **EN:** Widened the angular span of the 3 bronze arcs around the core.
3. **`DarkLord-Wood-Amber/zoom-in` & `zoom-out` (llamas / flames)**
   - **ES:** Se amplió el tamaño de las llamas y se añadió una segunda capa interior brillante (`#fabd2f`) para que no quedaran ocultas por el aro.
   - **EN:** Enlarged the flames and added a bright inner layer (`#fabd2f`) so they remain visible around the magnifying ring.
4. **`DarkLord-Iron-Crimson/ns-resize` (espiras de resorte / spring coils)**
   - **ES:** Se aumentó la altura de la cámara, el ancho de las 3 espiras y su separación vertical para una lectura nítida a `48 px`.
   - **EN:** Increased chamber height, coil width, and vertical spacing of the 3 coils for crisp readability at `48 px`.
5. **Symlinks y BusyBox (`left_ptr_watch`)**
   - **ES:** Se corrigió el enlace `left_ptr_watch` y se validaron los 216 enlaces con `find -L <dir> -type l` (compatible con BusyBox).
   - **EN:** Fixed the `left_ptr_watch` symlink and verified all 216 symlinks with BusyBox-compatible `find -L <dir> -type l`.

### Matriz QA / QA Summary

| Prueba / Check | Estado / Status | Detalle / Details |
| :--- | :---: | :--- |
| `cargo build --release` & `clippy -D warnings` | **PASS** | 0 errores / errors, 0 advertencias / warnings |
| SVGs (`viewBox="0 0 64 64"`) | **PASS** | 64/64 válidos / valid, 64 SHA-256 distintos / unique |
| PNGs (`20..48 px`) | **PASS** | 512/512 válidos / valid |
| Binarios Xcursor / Xcur binaries | **PASS** | 64/64 válidos / valid (8 chunks c/u / each) |
| Symlinks (BusyBox) | **PASS** | 216/216 sin enlaces rotos / zero broken links |
| `index.theme` | **PASS** | 4 archivos INI válidos con `Inherits=Adwaita` |
