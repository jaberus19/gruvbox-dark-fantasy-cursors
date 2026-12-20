# Proceso Creativo, Evolución Visual y Registro de QA

Este documento reconstruye la historia completa de **cursor-gen-gruvbox** a partir de los informes y referencias originales conservados en [`docs/cursores/`](cursores/).

- [`Informe de Diseño y Especificaciones — Cursores Dark Fantasy Gruvbox.pdf`](cursores/Informe%20de%20Dise%C3%B1o%20y%20Especificaciones%20%E2%80%94%20Cursores%20Dark%20Fantasy%20Gruvbox.pdf)
- [`Informe Técnico y de Diseño — Cursores Dark Fantasy Gruvbox.pdf`](cursores/Informe%20T%C3%A9cnico%20y%20de%20Dise%C3%B1o%20%E2%80%94%20Cursores%20Dark%20Fantasy%20Gruvbox.pdf)

---

## 1. Contexto y objetivo

El objetivo fue reemplazar los cursores genéricos de oficina en **Alpine Linux + XFCE (X11)** por una suite con identidad de fantasía oscura que armonizara con una terminal y escritorio **Gruvbox Dark** cálido (`#2b211b` madera oscura, `#ebdbb2` crema y `#c64600` ámbar tostado), manteniendo un peso mínimo (0 impacto perceptible en RAM/CPU) y compilación reproducible en **Rust puro** sin dependencias externas (`rsvg-convert` + `xcursorgen`).

---

## 2. Fase Conceptual: Las 8 iteraciones previas

| Iteración | Enfoque visual | Decisión y evolución |
| :---: | :--- | :--- |
| **1** | **Concepto inicial ilustrado (4 temáticas)** | Se exploraron 4 conceptos ricos en detalle pictórico: *Hollow Knight: The Nail*, *Warhammer: Grimdark Servo-Skull*, *Albion: Cursed Gauntlet* y *Dark Lord: Helm of the Shadows* (con estados `pointer`, `busy`, `link` y hotspot en `0,0`). Resultaron demasiado recargados en capas e ilustración para un cursor de escritorio en Linux. |
| **2** | **Reducción a vector plano** | Se simplificaron los sombreados pictóricos hacia bordes negros gruesos y rellenos sólidos. Mejoró la legibilidad a escala pequeña, aunque seguía percibiéndose más como dibujo ilustrado que como icono ligero de sistema. |
| **3** | **Line-art puro 2D (estilo Linux)** | Salto decisivo a contorno (`outline`) sobre fondo oscuro con cuadrícula de `32×32 px` para los estados esenciales (*Pointer*, *Busy*, *Link*, *Text*). Se alcanzó la estructura correcta, pero los trazos todavía se sentían genéricos. |
| **4** | **Blueprint técnico con identidad** | Se incorporó un lenguaje de plano técnico (ejes a 45°, anclajes vectoriales, indicadores de escala y marcas de hotspot) sobre los 4 universos, lo que dio profundidad sin perder minimalismo y permitió decidir qué temáticas descartar. |
| **5** | **Descarte de Hollow Knight y Albion + formato dual** | Se **descartaron definitivamente** *Hollow Knight: The Nail* y *Albion: Cursed Gauntlet*. Quedaron únicamente **Warhammer (*Adeptus Servo-Skull*)** y **Dark Lord (*Helm of the Shadows*)**, comparando arriba el plano técnico con paleta Gruvbox (`#2b211b`, `#ebdbb2`, `#c64600`, `#fabd2f`, `#cc241d`) y abajo los 5 contornos puros (*Pointer*, *Busy*, *Link*, *Text*, *Move*). |
| **6** | **Unicolor cálido madera y ámbar** | Se eliminó el relleno policromático para probar line-art monocromático crema sobre `#2b211b`. Validó la armonía con la terminal, pero evidenció que la línea sola se sentía demasiado «muerta» sin puntos focales. |
| **7** | **Variantes de paleta y acentos focales** | Se añadieron micro-acentos estratégicos (grietas, tornillos, remaches, gemas, ojos, relieves) en 4 variantes cromáticas: **A** (*Gruvbox Wood & Amber*), **B** (*Grimdark Forge: Iron & Blood Crimson*), **C** (*Ancient Relic: Bronze & Emerald Gold*) y **D** (*Cybernetic Plasma: Copper & Solar Orange*, descartada para producción). |
| **8** | **Hoja final de sets seleccionados** | Se cerró la selección definitiva: Opción A completa (`Mechanicus-Wood-Amber` + `DarkLord-Wood-Amber`), Opción B solo Dark Lord (`DarkLord-Iron-Crimson`) y Opción C solo Mechanicus (`Mechanicus-Bronze-Emerald`), generando la referencia oficial [`cursors.jpeg`](cursores/cursors.jpeg) y [`cursors2.jpeg`](cursores/cursors2.jpeg). |

![Hoja final de referencia inicial](cursores/cursors.jpeg)

---

## 3. Fase 1: 20 cursores base (`cursors2.jpeg`)

Se reescribió `src/main.rs` eliminando cualquier reciclaje entre temas para generar **20 funciones SVG independientes** (`viewBox="0 0 64 64"`), compiladas en 8 tamaños (`20..48 px`), **160 PNGs**, **20 binarios Xcursor** y **112 symlinks** (28 por tema):

- **`Mechanicus-Wood-Amber`**: `left_ptr` (Servo-Skull + engranaje dentado + cables + ojos ámbar), `watch` (engranaje con pernos + reactor ámbar), `hand2` (retícula telescópica + punto láser ámbar), `xterm` (viga I-beam remachada + filamento ardiente), `fleur` (cruz astrolabio con 4 llaves + perno óptico).
- **`DarkLord-Wood-Amber`**: `left_ptr` (yelmo cornudo + cresta + espada biselada + visera brasa), `watch` (corona gótica de 5 púas + llamas multicapa), `hand2` (espada bastarda biselada + gema en pomo), `xterm` (pilar gótico con puntas de lanza + runa ardiente), `fleur` (cruz estrella de alabarda + anillo de fuego).
- **`DarkLord-Iron-Crimson`**: `left_ptr` (yelmo angular remachado + corona + espada dentada + visera láser), `watch` (sello rúnico circular con 8 púas y núcleo carmesí, sin llamas), `hand2` (daga serrada + canal sangrante + guarda espinosa), `xterm` (columna gótica con ganchos asimétricos, remaches y grieta carmesí), `fleur` (shuriken de 4 cuchillas biseladas + rubí central).
- **`Mechanicus-Bronze-Emerald`**: `left_ptr` (Servo-Skull de bronce + medio engranaje biónico + plasma verde + lente esmeralda), `watch` (bobina de plasma de 3 arcos + arcos eléctricos + núcleo verde), `hand2` (ocular hexagonal + diafragma de 6 láminas + núcleo esmeralda), `xterm` (tubo de vacío + bobinado cobre + plasma verde), `fleur` (cruz vectorial de circuitos + placas hexagonales + nodo esmeralda).

**Hotspots escalados (`0..S-1`)**:
- `left_ptr`: `round(2.5 * S / 32.0)` → `(2,2)` en `20 px`, `(3,3)` en `32 px`, `(4,4)` en `48 px`.
- `hand2` (espadas DarkLord): `round(3.0 * S / 32.0)` → `(2,2)` en `20 px`, `(3,3)` en `32 px`, `(5,5)` en `48 px`.
- Resto centrado en `(S/2, S/2)`.

---

## 4. Fase 2: 44 cursores de sistema y bordes

Al probar los cursores en vivo se detectó que los bordes de ventanas (`bottom_side`, `ns-resize`), las esquinas (`nwse-resize` / `nesw-resize`) y las lupas de zoom en Firefox (`zoom-in` / `zoom-out`) hacían *fallback* a la flecha negra de Adwaita.

A partir de [`cursors-system.jpeg`](cursores/cursors-system.jpeg) y [`cursors-resizes.jpeg`](cursores/cursors-resizes.jpeg), se añadieron **11 piezas nuevas × 4 temas = 44 SVGs** preservando intactos los 20 base:

- `ns-resize`, `ew-resize`, `nwse-resize`, `nesw-resize`
- `zoom-in`, `zoom-out`, `not-allowed`
- `bottom_side`, `top_side`, `left_side`, `right_side`

Con esto se alcanzaron **64 SVGs únicos**, **512 PNGs**, **64 binarios Xcur** y **216 symlinks X11/GTK** (54 por tema).

---

## 5. Hallazgos de QA y correcciones visuales aplicadas

Durante la auditoría visual sobre fondos oscuros y claros se detectaron y corrigieron los siguientes detalles:

1. **Shuriken en `DarkLord-Iron-Crimson/fleur` (Fase 1)**
   - *Hallazgo*: pérdida de definición del contorno del shuriken sobre fondos oscuros.
   - *Corrección*: se añadieron aristas especulares aceradas (`#f5f2ee`) para reforzar el contraste metálico alrededor del rubí central.
2. **Arcos en `Mechanicus-Bronze-Emerald/watch` (Fase 1)**
   - *Hallazgo*: los 3 arcos de bronce alrededor del núcleo se leían demasiado cortos/cerrados.
   - *Corrección*: se amplió la amplitud angular de los 3 arcos de bronce para equilibrar la silueta circular del reactor.
3. **Llamas en `DarkLord-Wood-Amber/zoom-in` y `zoom-out` (Fase 2)**
   - *Hallazgo*: las llamas quedaban casi ocultas detrás del aro dorado de la lupa.
   - *Corrección*: se aumentó la altura y anchura de las llamas y se añadió una segunda capa interior brillante (`#fabd2f`) para enmarcar claramente la lupa.
4. **Espiras de resorte en `DarkLord-Iron-Crimson/ns-resize` (Fase 2)**
   - *Hallazgo*: las 3 espiras del resorte carmesí se veían demasiado juntas incluso a `48 px`.
   - *Corrección*: se incrementó la altura de la cámara, el ancho de las espiras y su separación vertical para lograr una lectura nítida.
5. **Symlink `left_ptr_watch` y compatibilidad BusyBox (Fase 1)**
   - *Hallazgo*: corrección del enlace previo de `left_ptr_watch` y validación usando `find -L <dir> -type l` por compatibilidad con BusyBox en Alpine Linux.

### Matriz consolidada de QA

| Prueba | Estado | Resultado |
| :--- | :---: | :--- |
| Compilación y análisis estático | **PASS** | `cargo build --release` y `cargo clippy --all-targets -- -D warnings`: 0 errores, 0 advertencias. |
| Integridad y unicidad de SVGs | **PASS** | 64/64 XML válidos (`viewBox="0 0 64 64"`), 64 SHA-256 distintos, 20/20 base idénticos byte a byte. |
| Integridad de PNGs | **PASS** | 512/512 PNGs válidos en las 8 escalas (`20..48 px`). |
| Binarios Xcursor | **PASS** | 64/64 validados (`Xcursor data`, 8 chunks cada uno, hotspots dentro de `0..S-1`). |
| Auditoría de symlinks (BusyBox) | **PASS** | 216/216 verificados, 0 enlaces rotos. |
| Archivos `index.theme` | **PASS** | 4 archivos INI válidos con `Inherits=Adwaita`. |
