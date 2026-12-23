# Diseños Previos y Descartados / Previous & Discarded Designs

> **Estado / Status:** **Pendiente de expansión a set completo (16 cursores por set)** / **Pending expansion to full 16-cursor sets**
>
> **Fuente de verdad / Source of truth:** Imágenes extraídas directamente de los 2 informes PDF en [`docs/cursores/`](../). No se han inventado detalles ni conceptos fuera de lo documentado en esos informes.

---

## 1. Conceptos descartados por expandir a 16 cursores

Los sets actuales implementados tienen **16 cursores únicos cada uno** (`left_ptr`, `watch`, `hand2`, `xterm`, `fleur`, `ns-resize`, `ew-resize`, `nwse-resize`, `nesw-resize`, `zoom-in`, `zoom-out`, `not-allowed`, `top_side`, `bottom_side`, `left_side`, `right_side`).

| Diseño / Theme | Origen en informes | Qué existe hoy conceptualmente | Qué falta por construir (para llegar a 16) | Estado |
| :--- | :--- | :--- | :--- | :--- |
| **Hollow Knight: The Nail** | PDF 1, Iteraciones 1–4 (descartado en Iter. 5) | Concepto base de puntero (`left_ptr`), carga (`busy`/`watch`), enlace (`link`/`hand2`) y referencias de `text`/`blueprint` en láminas de Iter. 1–4. | `fleur`, `ns-resize`, `ew-resize`, `nwse-resize`, `nesw-resize`, `zoom-in`, `zoom-out`, `not-allowed`, `top_side`, `bottom_side`, `left_side`, `right_side` (además de finalizar los SVGs de los 4–5 base en Rust). | Pendiente de expansión a set completo |
| **Albion Online: Cursed Gauntlet** | PDF 1, Iteraciones 1–4 (descartado en Iter. 5) | Concepto base de puntero (`left_ptr`), carga (`busy`/`watch`), enlace (`link`/`hand2`) y referencias de `text`/`blueprint` en láminas de Iter. 1–4. | `fleur`, `ns-resize`, `ew-resize`, `nwse-resize`, `nesw-resize`, `zoom-in`, `zoom-out`, `not-allowed`, `top_side`, `bottom_side`, `left_side`, `right_side` (además de finalizar los SVGs de los 4–5 base en Rust). | Pendiente de expansión a set completo |
| **Variante D — Cybernetic Plasma** *(Copper & Solar Orange)* | PDF 1, Iteración 7 (no pasó a producción) | Paleta cromática (`#181512`, cobre `#d65d0e`, naranja solar `#fe8019`) aplicada al puntero `left_ptr` sobre las siluetas de *Servo-Skull* y *Dark Lord Helm*. | Los otros **15 cursores** (`watch`, `hand2`, `xterm`, `fleur`, `ns-resize`, `ew-resize`, `nwse-resize`, `nesw-resize`, `zoom-in`, `zoom-out`, `not-allowed`, `top_side`, `bottom_side`, `left_side`, `right_side`) y la implementación completa en Rust. | Pendiente de expansión a set completo |

---

## 2. Galería visual cronológica (extraída de los informes PDF)

### Iteración 1 — Concepto inicial ilustrado (4 temáticas)
*Prompt documentado:* *"no he encontrado nada aun, podria ayudar a buscar y o crear unos disennos de ejemplo"*

![Iteración 1 — Ilustración 4 temáticas](iter1-ilustracion-4-tematicas.jpg)

### Iteración 2 — Reducción a vector plano
*Prompt documentado:* *"se ve perro pero me gustaria algo mucho mas minimalista, mas contorno que otra cosa, no se si me explico? decorado con color pero sin tantas capas"*

![Iteración 2 — Vector plano](iter2-vector-plano.jpg)

### Iteración 3 — Line-art puro 2D estilo Linux
*Prompt documentado:* *"me refiero a que el dibujado se en lineas, en sirueta con contorno, colores decorado pero no un dibujo algo mas al estilo linux todo super basico"*

![Iteración 3 — Line-art 2D](iter3-line-art-2d.jpg)

### Iteración 4 — Blueprint técnico (ejes, anclajes y hotspot)
*Prompt documentado:* *"exacto pero muy generico dale mas vida, decoralo mas como sifuera suoer basico pero con mas apartado tecnico y visual para darla mas identidad y profundidad a lo que se ve y se aprecie, pero la idea es esa"*

![Iteración 4 — Blueprint técnico](iter4-blueprint-tecnico.jpg)

### Iteración 5 — Descarte de Hollow Knight y Albion + formato dual
*Prompt documentado:* *"los que mas me gustan son los de darklord y warhammer los otros se descartan, podria hacer que combine en disenno a mi interfaz? tanto en el ultimo formato que pusiste como el anterior mas de linea"*

![Iteración 5 — Formato dual Warhammer y Dark Lord](iter5-dual-warhammer-darklord.jpg)

### Iteración 6 — Unicolor cálido madera y ámbar
*Prompt documentado:* *"pero ponlo todo con tono de mi interfaz, con color madera o calido y no te enfoques en el dibujado o coloreado sino unicolor con tonos y line art que combine con mi sistema"*

![Iteración 6 — Unicolor madera y ámbar](iter6-unicolor-madera-ambar.jpg)

### Iteración 7 — Variantes de paleta A, B, C y **D (descartada)**
*Prompt documentado:* *"ponle peque;os detalles de color para resaltar, grietas, tornillos gemas, ojos, relieves, sombras con un enfoque minimalista de terminal..."*

![Iteración 7 — Variantes de paleta](iter7-variantes-paleta-y-variante-d.jpg)

### Iteración 8 — Referencia oficial inicial
*Prompt documentado:* *"dame la opcion a completa la b la del lord y la c solo el mechanicus"*

![Iteración 8 — Referencia oficial inicial](iter8-referencia-oficial-inicial.jpg)

---

## 3. Material adicional extraído del Informe Técnico (PDF 2)

| Hoja de contacto Fase 1 (PDF) | Vista en `xfce4-mouse-settings` | Propuesta conceptual 3 vertientes Fase 2 |
| :---: | :---: | :---: |
| ![Hoja Fase 1](fase1-contact-sheet-pdf.jpg) | ![XFCE settings](fase1-xfce-mouse-settings.jpg) | ![Propuesta 3 vertientes](fase2-propuesta-3-vertientes.jpg) |
