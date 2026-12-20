//! Generador de cursores X11 (Dark Fantasy × Gruvbox Dark) sin dependencias externas.
//! Zero-dependency X11 cursor generator (Dark Fantasy × Gruvbox Dark).
//! Genera / Generates: 4 temas, 64 SVGs, 512 PNGs (20..48 px), 64 Xcur, 216 symlinks.

use std::env;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Identificadores de los 4 temas / Identifiers for the 4 cursor themes.
#[derive(Clone, Copy)]
enum ThemeId {
    MechanicusWoodAmber,
    DarkLordWoodAmber,
    DarkLordIronCrimson,
    MechanicusBronzeEmerald,
}

/// Metadatos para `index.theme` y carpeta de salida / Metadata for `index.theme` and output dir.
struct ThemeSpec {
    id: ThemeId,
    name: &'static str,
    comment: &'static str,
}

/// Tipo de punto activo (hotspot) escalado al tamaño S / Hotspot kind scaled to size S.
#[derive(Clone, Copy)]
enum HotspotKind {
    /// Punta de flecha / Pointer tip: round(2.5 * S / 32.0) -> (5, 5) en 64x64
    LeftPtr,
    /// Punta de espada o daga / Sword or dagger tip: round(3.0 * S / 32.0) -> (6, 6) en 64x64
    SwordTip,
    /// Centro exacto / Exact center: (S / 2, S / 2) -> (32, 32) en 64x64
    Center,
}

impl HotspotKind {
    /// Calcula coordenadas `(x, y)` dentro de `0..size-1` / Computes clamped `(x, y)` coords.
    fn coords(self, size: u32) -> (u32, u32) {
        let max_coord = (size - 1) as f64;
        match self {
            HotspotKind::LeftPtr => {
                let c = (2.5 * size as f64 / 32.0).round().clamp(0.0, max_coord) as u32;
                (c, c)
            }
            HotspotKind::SwordTip => {
                let c = (3.0 * size as f64 / 32.0).round().clamp(0.0, max_coord) as u32;
                (c, c)
            }
            HotspotKind::Center => {
                let c = (size / 2).min(size - 1);
                (c, c)
            }
        }
    }
}

/// Definición de un cursor / Single cursor definition (name, hotspot, SVG markup).
struct CursorDef {
    name: &'static str,
    hotspot: HotspotKind,
    svg: String,
}

/// Envuelve el cuerpo SVG en un lienzo 64x64 / Wraps SVG body in a 64x64 canvas.
fn svg_wrap(body: &str) -> String {
    format!(
        r##"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" shape-rendering="geometricPrecision">
{body}
</svg>
"##
    )
}

// ============================================================================
// SET 1: MECHANICUS-WOOD-AMBER (#2b211b, #ebdbb2, #c64600, #fabd2f)
// ============================================================================

/// 1.1 Mechanicus-Wood-Amber — left_ptr
/// Servo-Skull con engranaje de latón dentado posterior, punta superior-izquierda en (5,5),
/// cables corrugados, mandíbula mecánica y ojos ámbar incandescentes.
fn svg_mwa_left_ptr() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mwa_brass" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#e8c77b"/>
      <stop offset="48%" stop-color="#b58338"/>
      <stop offset="100%" stop-color="#69461a"/>
    </linearGradient>
    <linearGradient id="mwa_bone" x1="0.15" y1="0.05" x2="0.85" y2="0.95">
      <stop offset="0%" stop-color="#fbf1c7"/>
      <stop offset="42%" stop-color="#ebdbb2"/>
      <stop offset="78%" stop-color="#c9b48c"/>
      <stop offset="100%" stop-color="#8f7858"/>
    </linearGradient>
    <radialGradient id="mwa_eye" cx="45%" cy="42%" r="55%">
      <stop offset="0%" stop-color="#fff8d6"/>
      <stop offset="35%" stop-color="#fabd2f"/>
      <stop offset="75%" stop-color="#c64600"/>
      <stop offset="100%" stop-color="#6e1e00"/>
    </radialGradient>
    <radialGradient id="mwa_eye_halo" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#fabd2f" stop-opacity="0.7"/>
      <stop offset="100%" stop-color="#c64600" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Punta-diente biselada del engranaje hacia (5, 5) para precisión de puntero -->
  <polygon points="5,5 25,13 13,25" fill="url(#mwa_brass)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
  <polygon points="5,5 19,19 13,25" fill="#69461a"/>
  <line x1="6.8" y1="6.8" x2="21" y2="13.5" stroke="#fbf1c7" stroke-width="1.3" stroke-linecap="round"/>

  <!-- Engranaje de latón dentado posterior (12 dientes robustos) -->
  <g transform="translate(34, 33)" stroke="#2b211b" stroke-width="2.2" stroke-linejoin="round">
    <rect x="-4.0" y="-26.5" width="8.0" height="53" rx="1.4" fill="url(#mwa_brass)"/>
    <rect x="-4.0" y="-26.5" width="8.0" height="53" rx="1.4" fill="url(#mwa_brass)" transform="rotate(30)"/>
    <rect x="-4.0" y="-26.5" width="8.0" height="53" rx="1.4" fill="url(#mwa_brass)" transform="rotate(60)"/>
    <rect x="-4.0" y="-26.5" width="8.0" height="53" rx="1.4" fill="url(#mwa_brass)" transform="rotate(90)"/>
    <rect x="-4.0" y="-26.5" width="8.0" height="53" rx="1.4" fill="url(#mwa_brass)" transform="rotate(120)"/>
    <rect x="-4.0" y="-26.5" width="8.0" height="53" rx="1.4" fill="url(#mwa_brass)" transform="rotate(150)"/>
    <circle cx="0" cy="0" r="21.5" fill="url(#mwa_brass)" stroke="#2b211b" stroke-width="2.6"/>
    <circle cx="0" cy="0" r="18.2" fill="none" stroke="#523514" stroke-width="1.6"/>
    <path d="M -14.5 11 A 18.2 18.2 0 0 1 11 -14.5" fill="none" stroke="#f5d996" stroke-width="1.2" stroke-linecap="round"/>
  </g>

  <!-- Cables corrugados mecánicos bajo los pómulos -->
  <path d="M 19.5 41.5 C 14.5 45.5 16.5 53 25 53.5" fill="none" stroke="#2b211b" stroke-width="5.6" stroke-linecap="round"/>
  <path d="M 19.5 41.5 C 14.5 45.5 16.5 53 25 53.5" fill="none" stroke="#a66224" stroke-width="3.0" stroke-linecap="round"/>
  <path d="M 19.5 41.5 C 14.5 45.5 16.5 53 25 53.5" fill="none" stroke="#2b211b" stroke-width="3.2" stroke-dasharray="1.8 2.2"/>

  <path d="M 48.5 41.5 C 53.5 45.5 51.5 53 43 53.5" fill="none" stroke="#2b211b" stroke-width="5.6" stroke-linecap="round"/>
  <path d="M 48.5 41.5 C 53.5 45.5 51.5 53 43 53.5" fill="none" stroke="#854b19" stroke-width="3.0" stroke-linecap="round"/>
  <path d="M 48.5 41.5 C 53.5 45.5 51.5 53 43 53.5" fill="none" stroke="#2b211b" stroke-width="3.2" stroke-dasharray="1.8 2.2"/>

  <!-- Cráneo Servo-Skull con relieve biselado -->
  <path d="M 34 16.5
           C 44 16.5 50 23 50 32.5
           C 50 38 47.5 42 44.5 44.2
           L 43 49.5
           L 41 55.5
           C 41 57.5 38 59 34 59
           C 30 59 27 57.5 27 55.5
           L 25 49.5
           L 23.5 44.2
           C 20.5 42 18 38 18 32.5
           C 18 23 24 16.5 34 16.5 Z"
        fill="url(#mwa_bone)" stroke="#2b211b" stroke-width="2.8" stroke-linejoin="round"/>

  <!-- Bisel iluminado superior-izquierdo y sombra de pómulos -->
  <path d="M 20.5 31 C 20.5 23.5 25.8 18.8 34 18.8 C 37.8 18.8 41 20 43.2 21.8"
        fill="none" stroke="#fbf1c7" stroke-width="1.6" stroke-linecap="round"/>
  <path d="M 44 39.5 C 46.8 39 47.5 41.8 44 44.5 L 41.2 44.5 Z" fill="#6b563c"/>
  <path d="M 24 39.5 C 21.2 39 20.5 41.8 24 44.5 L 26.8 44.5 Z" fill="#856e50"/>

  <!-- Micro-grietas craneales -->
  <polyline points="38.5,17.2 36.2,22.2 38.0,25.5" fill="none" stroke="#2b211b" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"/>
  <line x1="36.2" y1="22.2" x2="33.8" y2="23.8" stroke="#2b211b" stroke-width="0.9" stroke-linecap="round"/>
  <polyline points="26.2,21.5 27.6,24.2" fill="none" stroke="#786145" stroke-width="1.0" stroke-linecap="round"/>

  <!-- Cuencas oculares y ojos ámbar incandescentes -->
  <circle cx="28" cy="36.2" r="5.3" fill="#2b211b"/>
  <circle cx="40" cy="36.2" r="5.3" fill="#2b211b"/>
  <circle cx="28" cy="36.2" r="6.8" fill="url(#mwa_eye_halo)"/>
  <circle cx="40" cy="36.2" r="6.8" fill="url(#mwa_eye_halo)"/>
  <circle cx="28" cy="36.2" r="3.8" fill="url(#mwa_eye)"/>
  <circle cx="40" cy="36.2" r="3.8" fill="url(#mwa_eye)"/>
  <circle cx="27.0" cy="35.1" r="1.1" fill="#fff8d6"/>
  <circle cx="39.0" cy="35.1" r="1.1" fill="#fff8d6"/>

  <!-- Cavidad nasal esculpida -->
  <polygon points="34,39.5 31.3,45.2 34,44.2 36.7,45.2" fill="#2b211b"/>

  <!-- Mandíbula mecánica con dientes y remaches de latón -->
  <rect x="27" y="48.5" width="14" height="8.2" rx="1.8" fill="#d5c4a1" stroke="#2b211b" stroke-width="1.8"/>
  <rect x="34" y="48.5" width="7" height="8.2" rx="1.2" fill="#a89984"/>
  <line x1="27" y1="52.6" x2="41" y2="52.6" stroke="#2b211b" stroke-width="1.3"/>
  <line x1="30.5" y1="48.5" x2="30.5" y2="56.7" stroke="#2b211b" stroke-width="1.4"/>
  <line x1="34" y1="48.5" x2="34" y2="56.7" stroke="#2b211b" stroke-width="1.5"/>
  <line x1="37.5" y1="48.5" x2="37.5" y2="56.7" stroke="#2b211b" stroke-width="1.4"/>
  <!-- Anclajes de cables en mandíbula -->
  <circle cx="24.2" cy="52.5" r="2.2" fill="#b58338" stroke="#2b211b" stroke-width="1.3"/>
  <circle cx="43.8" cy="52.5" r="2.2" fill="#8c6223" stroke="#2b211b" stroke-width="1.3"/>
"##,
    )
}

/// 1.2 Mechanicus-Wood-Amber — watch
/// Engranaje industrial de dientes gruesos, pernos en relieve y reactor central ámbar brillante.
fn svg_mwa_watch() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mwa_w_brass" x1="0.1" y1="0.1" x2="0.9" y2="0.9">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="45%" stop-color="#bd893a"/>
      <stop offset="100%" stop-color="#613f16"/>
    </linearGradient>
    <linearGradient id="mwa_w_inner" x1="0.2" y1="0.2" x2="0.8" y2="0.8">
      <stop offset="0%" stop-color="#7a5321"/>
      <stop offset="100%" stop-color="#3b2612"/>
    </linearGradient>
    <radialGradient id="mwa_w_core" cx="46%" cy="44%" r="54%">
      <stop offset="0%" stop-color="#fffbe0"/>
      <stop offset="32%" stop-color="#fabd2f"/>
      <stop offset="70%" stop-color="#d65d0e"/>
      <stop offset="100%" stop-color="#8c2d00"/>
    </radialGradient>
    <radialGradient id="mwa_w_halo" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#fabd2f" stop-opacity="0.85"/>
      <stop offset="60%" stop-color="#c64600" stop-opacity="0.35"/>
      <stop offset="100%" stop-color="#c64600" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- 10 Dientes industriales gruesos y biselados -->
  <g transform="translate(32, 32)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round">
    <rect x="-4.8" y="-27.5" width="9.6" height="55" rx="1.8" fill="url(#mwa_w_brass)"/>
    <rect x="-4.8" y="-27.5" width="9.6" height="55" rx="1.8" fill="url(#mwa_w_brass)" transform="rotate(36)"/>
    <rect x="-4.8" y="-27.5" width="9.6" height="55" rx="1.8" fill="url(#mwa_w_brass)" transform="rotate(72)"/>
    <rect x="-4.8" y="-27.5" width="9.6" height="55" rx="1.8" fill="url(#mwa_w_brass)" transform="rotate(108)"/>
    <rect x="-4.8" y="-27.5" width="9.6" height="55" rx="1.8" fill="url(#mwa_w_brass)" transform="rotate(144)"/>
  </g>

  <!-- Disco principal del engranaje -->
  <circle cx="32" cy="32" r="21.5" fill="url(#mwa_w_brass)" stroke="#2b211b" stroke-width="2.8"/>
  <!-- Ranura torneada y bisel metálico -->
  <circle cx="32" cy="32" r="18.2" fill="none" stroke="#4a3014" stroke-width="1.8"/>
  <path d="M 18 44 A 18.5 18.5 0 0 1 44 18" fill="none" stroke="#fbf1c7" stroke-width="1.5" stroke-linecap="round"/>
  <circle cx="32" cy="32" r="14.2" fill="url(#mwa_w_inner)" stroke="#2b211b" stroke-width="2.2"/>

  <!-- 8 Pernos en relieve alrededor del anillo -->
  <g stroke="#2b211b" stroke-width="1.1">
    <circle cx="32" cy="14.5" r="2.0" fill="#fbf1c7"/>
    <circle cx="44.4" cy="19.6" r="2.0" fill="#e8c77b"/>
    <circle cx="49.5" cy="32" r="2.0" fill="#bd893a"/>
    <circle cx="44.4" cy="44.4" r="2.0" fill="#8f6024"/>
    <circle cx="32" cy="49.5" r="2.0" fill="#8f6024"/>
    <circle cx="19.6" cy="44.4" r="2.0" fill="#bd893a"/>
    <circle cx="14.5" cy="32" r="2.0" fill="#e8c77b"/>
    <circle cx="19.6" cy="19.6" r="2.0" fill="#fbf1c7"/>
  </g>

  <!-- Halo y reactor central ámbar incandescente -->
  <circle cx="32" cy="32" r="13.5" fill="url(#mwa_w_halo)"/>
  <circle cx="32" cy="32" r="10.2" fill="#2b211b"/>
  <circle cx="32" cy="32" r="8.6" fill="url(#mwa_w_core)" stroke="#fabd2f" stroke-width="1.1"/>
  <!-- Anillo de contención interno -->
  <circle cx="32" cy="32" r="5.2" fill="none" stroke="#fff3c4" stroke-width="0.9" stroke-opacity="0.7"/>
  <circle cx="29.8" cy="29.6" r="2.2" fill="#fffbe0"/>
"##,
    )
}

/// 1.3 Mechanicus-Wood-Amber — hand2
/// Retícula telescópica circular con marcas de calibración y punto central láser ámbar.
fn svg_mwa_hand2() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mwa_ret_brass" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="50%" stop-color="#b58338"/>
      <stop offset="100%" stop-color="#5e3d16"/>
    </linearGradient>
    <radialGradient id="mwa_ret_lens" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#3d2b1f" stop-opacity="0.72"/>
      <stop offset="75%" stop-color="#2b211b" stop-opacity="0.88"/>
      <stop offset="100%" stop-color="#1a120d" stop-opacity="0.94"/>
    </radialGradient>
    <radialGradient id="mwa_ret_laser" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#fffbe0"/>
      <stop offset="35%" stop-color="#fabd2f"/>
      <stop offset="70%" stop-color="#c64600" stop-opacity="0.75"/>
      <stop offset="100%" stop-color="#c64600" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Lente oscura translúcida para visibilidad sobre cualquier fondo -->
  <circle cx="32" cy="32" r="22.5" fill="url(#mwa_ret_lens)"/>

  <!-- Anillo exterior de latón biselado -->
  <circle cx="32" cy="32" r="22.5" fill="none" stroke="#2b211b" stroke-width="6.4"/>
  <circle cx="32" cy="32" r="22.5" fill="none" stroke="url(#mwa_ret_brass)" stroke-width="3.6"/>
  <path d="M 16.5 47.5 A 22.5 22.5 0 0 1 47.5 16.5" fill="none" stroke="#fbf1c7" stroke-width="1.2" stroke-linecap="round"/>

  <!-- Anillo interno de calibración -->
  <circle cx="32" cy="32" r="15.5" fill="none" stroke="#8c6223" stroke-width="1.6"/>
  <circle cx="32" cy="32" r="8.5" fill="none" stroke="#c64600" stroke-width="1.1" stroke-dasharray="3 2.5"/>

  <!-- Marcas de calibración diagonales y secundarias -->
  <g stroke="#e8c77b" stroke-width="1.5" stroke-linecap="round">
    <line x1="17.5" y1="17.5" x2="21.0" y2="21.0"/>
    <line x1="46.5" y1="17.5" x2="43.0" y2="21.0"/>
    <line x1="17.5" y1="46.5" x2="21.0" y2="43.0"/>
    <line x1="46.5" y1="46.5" x2="43.0" y2="43.0"/>
  </g>
  <g stroke="#a87932" stroke-width="1.1" stroke-linecap="round">
    <line x1="25.5" y1="13.5" x2="26.5" y2="16.2"/>
    <line x1="38.5" y1="13.5" x2="37.5" y2="16.2"/>
    <line x1="25.5" y1="50.5" x2="26.5" y2="47.8"/>
    <line x1="38.5" y1="50.5" x2="37.5" y2="47.8"/>
    <line x1="13.5" y1="25.5" x2="16.2" y2="26.5"/>
    <line x1="13.5" y1="38.5" x2="16.2" y2="37.5"/>
    <line x1="50.5" y1="25.5" x2="47.8" y2="26.5"/>
    <line x1="50.5" y1="38.5" x2="47.8" y2="37.5"/>
  </g>

  <!-- 4 Ejes cardinales de la retícula telescópica -->
  <g stroke="#2b211b" stroke-width="5.2" stroke-linecap="round">
    <line x1="32" y1="4.5" x2="32" y2="23.5"/>
    <line x1="32" y1="40.5" x2="32" y2="59.5"/>
    <line x1="4.5" y1="32" x2="23.5" y2="32"/>
    <line x1="40.5" y1="32" x2="59.5" y2="32"/>
  </g>
  <g stroke="url(#mwa_ret_brass)" stroke-width="2.4" stroke-linecap="round">
    <line x1="32" y1="5.2" x2="32" y2="23.5"/>
    <line x1="32" y1="40.5" x2="32" y2="58.8"/>
    <line x1="5.2" y1="32" x2="23.5" y2="32"/>
    <line x1="40.5" y1="32" x2="58.8" y2="32"/>
  </g>
  <!-- Filamentos interiores finos hasta el láser central -->
  <g stroke="#fabd2f" stroke-width="1.1" stroke-linecap="round">
    <line x1="32" y1="21" x2="32" y2="27.5"/>
    <line x1="32" y1="36.5" x2="32" y2="43"/>
    <line x1="21" y1="32" x2="27.5" y2="32"/>
    <line x1="36.5" y1="32" x2="43" y2="32"/>
  </g>

  <!-- Punto central láser ámbar con destello en cruz -->
  <circle cx="32" cy="32" r="7.5" fill="url(#mwa_ret_laser)"/>
  <circle cx="32" cy="32" r="3.4" fill="#c64600"/>
  <circle cx="32" cy="32" r="2.1" fill="#fabd2f"/>
  <circle cx="32" cy="32" r="1.0" fill="#fffbe0"/>
"##,
    )
}

/// 1.4 Mechanicus-Wood-Amber — xterm
/// Viga I-beam industrial remachada, filamento central ardiente y soportes mecánicos.
fn svg_mwa_xterm() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mwa_xt_plate" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#ebdbb2"/>
      <stop offset="35%" stop-color="#c29244"/>
      <stop offset="100%" stop-color="#613f18"/>
    </linearGradient>
    <linearGradient id="mwa_xt_shaft" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#d4a454"/>
      <stop offset="50%" stop-color="#7d5522"/>
      <stop offset="100%" stop-color="#4d3213"/>
    </linearGradient>
    <radialGradient id="mwa_xt_glow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#fff6c7" stop-opacity="0.95"/>
      <stop offset="45%" stop-color="#fabd2f" stop-opacity="0.75"/>
      <stop offset="85%" stop-color="#c64600" stop-opacity="0.35"/>
      <stop offset="100%" stop-color="#c64600" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Cuerpo estructural de la viga I-beam con soportes laterales -->
  <path d="M 15.5 6.5 L 48.5 6.5 L 48.5 16.5 L 43 18.5 L 43 45.5 L 48.5 47.5 L 48.5 57.5
           L 15.5 57.5 L 15.5 47.5 L 21 45.5 L 21 18.5 L 15.5 16.5 Z"
        fill="url(#mwa_xt_plate)" stroke="#2b211b" stroke-width="2.8" stroke-linejoin="round"/>

  <!-- Soportes mecánicos verticales (columnas laterales) -->
  <rect x="21.5" y="17.5" width="4.8" height="29" fill="url(#mwa_xt_shaft)" stroke="#2b211b" stroke-width="1.6"/>
  <rect x="37.7" y="17.5" width="4.8" height="29" fill="url(#mwa_xt_shaft)" stroke="#2b211b" stroke-width="1.6"/>

  <!-- Brillos biselados en las placas superior e inferior -->
  <line x1="17.5" y1="8.5" x2="46.5" y2="8.5" stroke="#fbf1c7" stroke-width="1.5" stroke-linecap="round"/>
  <line x1="17.5" y1="49.5" x2="46.5" y2="49.5" stroke="#fbf1c7" stroke-width="1.3" stroke-linecap="round"/>
  <line x1="17.5" y1="15.0" x2="46.5" y2="15.0" stroke="#472e13" stroke-width="1.4"/>
  <line x1="17.5" y1="55.8" x2="46.5" y2="55.8" stroke="#472e13" stroke-width="1.4"/>

  <!-- Cámara oscura central y halo del filamento -->
  <rect x="26.5" y="17.5" width="11" height="29" rx="1.2" fill="#2b211b"/>
  <ellipse cx="32" cy="32" rx="6.5" ry="13.5" fill="url(#mwa_xt_glow)"/>

  <!-- Filamento central ardiente (bobina incandescente) -->
  <polyline points="32,19 30.2,23 33.8,27 30.2,31.5 33.8,36 30.2,40.5 32,45"
            fill="none" stroke="#c64600" stroke-width="4.2" stroke-linecap="round" stroke-linejoin="round"/>
  <polyline points="32,19 30.2,23 33.8,27 30.2,31.5 33.8,36 30.2,40.5 32,45"
            fill="none" stroke="#fabd2f" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
  <polyline points="32,20.5 30.6,23.5 33.4,27 30.6,31.5 33.4,36 30.6,40 32,43.5"
            fill="none" stroke="#fffbe0" stroke-width="0.9" stroke-linecap="round" stroke-linejoin="round"/>

  <!-- Contactos superior e inferior del filamento -->
  <rect x="28.5" y="16.5" width="7" height="3.2" rx="0.8" fill="#e8c77b" stroke="#2b211b" stroke-width="1.2"/>
  <rect x="28.5" y="44.3" width="7" height="3.2" rx="0.8" fill="#b58338" stroke="#2b211b" stroke-width="1.2"/>

  <!-- 8 Remaches industriales en las bridas -->
  <g stroke="#2b211b" stroke-width="1.1">
    <circle cx="19.8" cy="11.6" r="1.9" fill="#fbf1c7"/>
    <circle cx="26.2" cy="11.6" r="1.6" fill="#e8c77b"/>
    <circle cx="37.8" cy="11.6" r="1.6" fill="#b58338"/>
    <circle cx="44.2" cy="11.6" r="1.9" fill="#8c6223"/>

    <circle cx="19.8" cy="52.4" r="1.9" fill="#fbf1c7"/>
    <circle cx="26.2" cy="52.4" r="1.6" fill="#e8c77b"/>
    <circle cx="37.8" cy="52.4" r="1.6" fill="#b58338"/>
    <circle cx="44.2" cy="52.4" r="1.9" fill="#8c6223"/>
  </g>
"##,
    )
}

/// 1.5 Mechanicus-Wood-Amber — fleur
/// Cruz astrolabio/mecánica con 4 brazos tipo llave de engranaje y perno central óptico.
fn svg_mwa_fleur() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mwa_fl_brass" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="50%" stop-color="#b58338"/>
      <stop offset="100%" stop-color="#5e3d16"/>
    </linearGradient>
    <linearGradient id="mwa_fl_steel" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#ebdbb2"/>
      <stop offset="52%" stop-color="#b8a586"/>
      <stop offset="100%" stop-color="#695843"/>
    </linearGradient>
    <radialGradient id="mwa_fl_core" cx="44%" cy="42%" r="55%">
      <stop offset="0%" stop-color="#fffbe0"/>
      <stop offset="35%" stop-color="#fabd2f"/>
      <stop offset="75%" stop-color="#c64600"/>
      <stop offset="100%" stop-color="#702000"/>
    </radialGradient>
  </defs>

  <!-- Aro astrolabio con topes cardinales (N, S, E, W) -->
  <g stroke="#2b211b" stroke-width="2.2" stroke-linejoin="round">
    <polygon points="32,6 36.2,14.5 27.8,14.5" fill="url(#mwa_fl_brass)"/>
    <polygon points="32,58 36.2,49.5 27.8,49.5" fill="#7d5522"/>
    <polygon points="6,32 14.5,27.8 14.5,36.2" fill="url(#mwa_fl_brass)"/>
    <polygon points="58,32 49.5,27.8 49.5,36.2" fill="#7d5522"/>
  </g>
  <circle cx="32" cy="32" r="17.5" fill="none" stroke="#2b211b" stroke-width="6.8"/>
  <circle cx="32" cy="32" r="17.5" fill="none" stroke="url(#mwa_fl_brass)" stroke-width="3.6"/>
  <path d="M 19.5 44.5 A 17.5 17.5 0 0 1 44.5 19.5" fill="none" stroke="#fbf1c7" stroke-width="1.1" stroke-linecap="round"/>

  <!-- 4 Brazos diagonales tipo llave mecánica (spanner) en cruz X -->
  <g transform="translate(32, 32)" stroke="#2b211b" stroke-width="2.4" stroke-linejoin="round">
    <!-- Brazo NW (-135°) -->
    <g transform="rotate(-135)">
      <path d="M -3.4 0 L -3.4 17.5 L -7.6 20.5 L -7.2 26.8 L -3.5 27.2 L -3.5 22.8 L 3.5 22.8 L 3.5 27.2 L 7.2 26.8 L 7.6 20.5 L 3.4 17.5 L 3.4 0 Z"
            fill="url(#mwa_fl_steel)"/>
      <line x1="-1.2" y1="6" x2="-1.2" y2="17" stroke="#fbf1c7" stroke-width="1.1"/>
    </g>
    <!-- Brazo NE (-45°) -->
    <g transform="rotate(-45)">
      <path d="M -3.4 0 L -3.4 17.5 L -7.6 20.5 L -7.2 26.8 L -3.5 27.2 L -3.5 22.8 L 3.5 22.8 L 3.5 27.2 L 7.2 26.8 L 7.6 20.5 L 3.4 17.5 L 3.4 0 Z"
            fill="url(#mwa_fl_steel)"/>
      <line x1="-1.2" y1="6" x2="-1.2" y2="17" stroke="#fbf1c7" stroke-width="1.1"/>
    </g>
    <!-- Brazo SE (45°) -->
    <g transform="rotate(45)">
      <path d="M -3.4 0 L -3.4 17.5 L -7.6 20.5 L -7.2 26.8 L -3.5 27.2 L -3.5 22.8 L 3.5 22.8 L 3.5 27.2 L 7.2 26.8 L 7.6 20.5 L 3.4 17.5 L 3.4 0 Z"
            fill="url(#mwa_fl_steel)"/>
    </g>
    <!-- Brazo SW (135°) -->
    <g transform="rotate(135)">
      <path d="M -3.4 0 L -3.4 17.5 L -7.6 20.5 L -7.2 26.8 L -3.5 27.2 L -3.5 22.8 L 3.5 22.8 L 3.5 27.2 L 7.2 26.8 L 7.6 20.5 L 3.4 17.5 L 3.4 0 Z"
            fill="url(#mwa_fl_steel)"/>
    </g>
  </g>

  <!-- Perno central óptico biselado con núcleo ámbar -->
  <circle cx="32" cy="32" r="9.4" fill="url(#mwa_fl_brass)" stroke="#2b211b" stroke-width="2.4"/>
  <circle cx="32" cy="32" r="6.4" fill="#2b211b"/>
  <circle cx="32" cy="32" r="5.0" fill="url(#mwa_fl_core)"/>
  <circle cx="30.6" cy="30.4" r="1.4" fill="#fffbe0"/>
"##,
    )
}

// ============================================================================
// SET 2: DARKLORD-WOOD-AMBER (#2b211b, #ebdbb2, #c64600, #fabd2f)
// ============================================================================

/// 2.1 DarkLord-Wood-Amber — left_ptr
/// Yelmo Dark Lord con cuernos curvos, cresta de púas afiladas, espada biselada detrás (punta 5,5)
/// y visera de brasa viva.
fn svg_dwa_left_ptr() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dwa_armor" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#d9bc8c"/>
      <stop offset="45%" stop-color="#8f6b3e"/>
      <stop offset="100%" stop-color="#45301d"/>
    </linearGradient>
    <linearGradient id="dwa_blade_l" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#fbf1c7"/>
      <stop offset="100%" stop-color="#c4b293"/>
    </linearGradient>
    <linearGradient id="dwa_horn" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#ebdbb2"/>
      <stop offset="55%" stop-color="#9c7a4e"/>
      <stop offset="100%" stop-color="#4f371e"/>
    </linearGradient>
    <radialGradient id="dwa_visor" cx="50%" cy="50%" r="55%">
      <stop offset="0%" stop-color="#fff9d6"/>
      <stop offset="45%" stop-color="#fabd2f"/>
      <stop offset="85%" stop-color="#c64600"/>
      <stop offset="100%" stop-color="#7a2000"/>
    </radialGradient>
  </defs>

  <!-- Espada biselada detrás del yelmo: punta exacta en (5, 5) -->
  <polygon points="5,5 28,17 17,28" fill="url(#dwa_blade_l)" stroke="#2b211b" stroke-width="2.8" stroke-linejoin="round"/>
  <polygon points="5,5 22.5,22.5 17,28" fill="#7c6850"/>
  <line x1="6.8" y1="6.8" x2="23.5" y2="17" stroke="#fbf1c7" stroke-width="1.4" stroke-linecap="round"/>

  <!-- Empuñadura y guarda de la espada emergiendo abajo-derecha -->
  <line x1="45" y1="45" x2="55.5" y2="55.5" stroke="#2b211b" stroke-width="6.4" stroke-linecap="round"/>
  <line x1="45.5" y1="45.5" x2="55" y2="55" stroke="#8c4214" stroke-width="3.0" stroke-linecap="round"/>
  <line x1="41.5" y1="53" x2="53" y2="41.5" stroke="#2b211b" stroke-width="5.4" stroke-linecap="round"/>
  <line x1="42" y1="52.5" x2="52.5" y2="42" stroke="#c99b4f" stroke-width="2.4" stroke-linecap="round"/>
  <circle cx="56.5" cy="56.5" r="3.4" fill="#c99b4f" stroke="#2b211b" stroke-width="2.0"/>
  <circle cx="56.5" cy="56.5" r="1.4" fill="#fabd2f"/>

  <!-- Cuernos curvos con anillos de hueso/bronce -->
  <path d="M 24 26 C 17 22 15.5 13 21.5 7.5 C 21.8 13.5 24.8 17.5 29.5 19.8 Z"
        fill="url(#dwa_horn)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
  <path d="M 19.5 15.5 L 23.2 14.2 M 20.5 19.2 L 24.8 17.8" stroke="#2b211b" stroke-width="1.2"/>

  <path d="M 46 26 C 53 22 54.5 13 48.5 7.5 C 48.2 13.5 45.2 17.5 40.5 19.8 Z"
        fill="#6b4e2e" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
  <path d="M 50.5 15.5 L 46.8 14.2 M 49.5 19.2 L 45.2 17.8" stroke="#2b211b" stroke-width="1.2"/>

  <!-- Púas laterales góticas y cresta afilada central -->
  <polygon points="15.5,30 22,27.5 21.5,35.5" fill="#d9bc8c" stroke="#2b211b" stroke-width="2.2" stroke-linejoin="round"/>
  <polygon points="54.5,30 48,27.5 48.5,35.5" fill="#5e4326" stroke="#2b211b" stroke-width="2.2" stroke-linejoin="round"/>
  <polygon points="35,7.5 39.2,21.5 30.8,21.5" fill="#ebdbb2" stroke="#2b211b" stroke-width="2.5" stroke-linejoin="round"/>
  <polygon points="35,7.5 39.2,21.5 35,21.5" fill="#7a5a34"/>

  <!-- Silueta del yelmo acorazado -->
  <path d="M 21.5 25.5
           L 35 18
           L 48.5 25.5
           L 50.5 42.5
           L 44.8 56.5
           L 38.5 52
           L 38.5 43
           L 35 46
           L 31.5 43
           L 31.5 52
           L 25.2 56.5
           L 19.5 42.5 Z"
        fill="url(#dwa_armor)" stroke="#2b211b" stroke-width="2.8" stroke-linejoin="round"/>

  <!-- Mitad derecha sombreada y ribete luminoso izquierdo -->
  <path d="M 35 18 L 48.5 25.5 L 50.5 42.5 L 44.8 56.5 L 38.5 52 L 38.5 43 L 35 46 Z" fill="#543c23" fill-opacity="0.65"/>
  <polyline points="22.5,26 35,19.4 47.5,26" fill="none" stroke="#fbf1c7" stroke-width="1.5" stroke-linejoin="round"/>
  <line x1="21.5" y1="28" x2="21" y2="42" stroke="#ebdbb2" stroke-width="1.3" stroke-linecap="round"/>

  <!-- Canal oscuro de la visera y puente nasal -->
  <polygon points="22.5,30.5 35,35.2 47.5,30.5 46.5,38.5 35,42.2 23.5,38.5" fill="#2b211b"/>
  <!-- Visera de brasa viva -->
  <polygon points="24.2,32.5 33.2,35.8 33.2,39.0 25.5,36.8" fill="url(#dwa_visor)"/>
  <polygon points="45.8,32.5 36.8,35.8 36.8,39.0 44.5,36.8" fill="url(#dwa_visor)"/>
  <line x1="26.5" y1="34.6" x2="31.8" y2="36.6" stroke="#fffbe0" stroke-width="1.2" stroke-linecap="round"/>
  <line x1="43.5" y1="34.6" x2="38.2" y2="36.6" stroke="#fffbe0" stroke-width="1.2" stroke-linecap="round"/>

  <!-- Puente nasal central biselado -->
  <polygon points="33.2,21 35,19.8 36.8,21 36.8,44 35,45.6 33.2,44" fill="#ebdbb2" stroke="#2b211b" stroke-width="1.5" stroke-linejoin="round"/>
  <polygon points="35,19.8 36.8,21 36.8,44 35,45.6" fill="#7a5a34"/>

  <!-- Ribetes dorados de mejillas -->
  <polyline points="23.5,43 26.5,53 30,50.5" fill="none" stroke="#c99b4f" stroke-width="1.3" stroke-linejoin="round"/>
  <polyline points="46.5,43 43.5,53 40,50.5" fill="none" stroke="#8c6223" stroke-width="1.3" stroke-linejoin="round"/>
"##,
    )
}

/// 2.2 DarkLord-Wood-Amber — watch
/// Corona de púas gótica envuelta en llamas ascendentes multicapa.
fn svg_dwa_watch() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dwa_fire_outer" x1="0.5" y1="1" x2="0.5" y2="0">
      <stop offset="0%" stop-color="#9e2a00"/>
      <stop offset="55%" stop-color="#d65d0e"/>
      <stop offset="100%" stop-color="#fabd2f"/>
    </linearGradient>
    <linearGradient id="dwa_fire_mid" x1="0.5" y1="1" x2="0.5" y2="0">
      <stop offset="0%" stop-color="#e66100"/>
      <stop offset="60%" stop-color="#fabd2f"/>
      <stop offset="100%" stop-color="#fff8d6"/>
    </linearGradient>
    <linearGradient id="dwa_crown_gold" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="48%" stop-color="#b57e2e"/>
      <stop offset="100%" stop-color="#573814"/>
    </linearGradient>
  </defs>

  <!-- Capa 1: Llamas exteriores ascendentes -->
  <path d="M 16 39
           C 11.5 28 16.5 17 22.5 12
           C 22.2 18.5 24.8 21.5 27.2 19.5
           C 26.2 12.5 29.8 6.5 33.2 4.5
           C 37.5 10 39.2 17 37.8 22
           C 41.2 19.5 43.2 15 43.5 11.5
           C 49.5 18.5 52 29 47.5 39 Z"
        fill="url(#dwa_fire_outer)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>

  <!-- Capa 2: Lenguas de fuego ámbar brillante -->
  <path d="M 21 39
           C 18.5 30 22 23 26.5 18.5
           C 27.2 23.5 29.2 25 30.8 22.8
           C 30.2 16.8 32.5 12 34.5 9.8
           C 38 15 39 21 37.8 26
           C 40.5 24 42.2 21 42.5 18.5
           C 45.5 24.5 45.5 32 42.5 39 Z"
        fill="url(#dwa_fire_mid)"/>

  <!-- Capa 3: Núcleo incandescente y chispas -->
  <path d="M 26.8 38 C 26.5 31.5 29.5 25.5 33 21.5 C 36 26 37.2 31.5 36.2 38 Z" fill="#fffbe0"/>
  <circle cx="15.5" cy="14" r="1.5" fill="#fabd2f"/>
  <circle cx="48.5" cy="12" r="1.4" fill="#fabd2f"/>
  <circle cx="24" cy="7.5" r="1.2" fill="#fff3c4"/>

  <!-- Corona de púas gótica (5 puntas afiladas) -->
  <path d="M 10.5 27
           L 19 36.5
           L 23.5 24.5
           L 28.5 35.5
           L 32 23
           L 35.5 35.5
           L 40.5 24.5
           L 45 36.5
           L 53.5 27
           L 49.2 52.5
           C 41 57.5 23 57.5 14.8 52.5 Z"
        fill="url(#dwa_crown_gold)" stroke="#2b211b" stroke-width="2.8" stroke-linejoin="round"/>

  <!-- Sombreado biselado derecho de la corona -->
  <path d="M 32 23 L 35.5 35.5 L 40.5 24.5 L 45 36.5 L 53.5 27 L 49.2 52.5 C 43 56 37.5 56.8 32 56.8 Z"
        fill="#4d3112" fill-opacity="0.45"/>
  <!-- Aristas luminosas en las púas -->
  <polyline points="12.5,29.5 19,37.5 23.5,26.8 28.5,36.8 32,25.2"
            fill="none" stroke="#fbf1c7" stroke-width="1.4" stroke-linejoin="round"/>

  <!-- Banda inferior remachada y gemas encendidas -->
  <path d="M 14.5 45.2 C 23.5 49 40.5 49 49.5 45.2 L 48.8 51.5 C 40.5 55.5 23.5 55.5 15.2 51.5 Z"
        fill="#472f17" stroke="#2b211b" stroke-width="1.8"/>

  <!-- Gema central romboidal de fuego -->
  <polygon points="32,46.2 35.8,50.5 32,54.8 28.2,50.5" fill="#c64600" stroke="#2b211b" stroke-width="1.4"/>
  <polygon points="32,47.8 34.0,50.5 32,53.2 30.0,50.5" fill="#fabd2f"/>
  <circle cx="31.5" cy="49.8" r="0.9" fill="#fffbe0"/>

  <!-- Gemas laterales y tachuelas -->
  <circle cx="21" cy="49.8" r="2.3" fill="#c64600" stroke="#2b211b" stroke-width="1.2"/>
  <circle cx="20.7" cy="49.4" r="1.0" fill="#fabd2f"/>
  <circle cx="43" cy="49.8" r="2.3" fill="#c64600" stroke="#2b211b" stroke-width="1.2"/>
  <circle cx="42.7" cy="49.4" r="1.0" fill="#fabd2f"/>
"##,
    )
}

/// 2.3 DarkLord-Wood-Amber — hand2
/// Espada bastarda con hoja biselada de dos tonos (mitad luz, mitad sombra), punta en (6,6),
/// guarda con púas y gema ardiente en el pomo.
fn svg_dwa_hand2() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dwa_sw_lit" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#fbf1c7"/>
      <stop offset="55%" stop-color="#ebdbb2"/>
      <stop offset="100%" stop-color="#bfa882"/>
    </linearGradient>
    <linearGradient id="dwa_sw_dark" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#9e8a6c"/>
      <stop offset="100%" stop-color="#524030"/>
    </linearGradient>
    <linearGradient id="dwa_sw_guard" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f0ce7d"/>
      <stop offset="50%" stop-color="#a8742a"/>
      <stop offset="100%" stop-color="#4d3113"/>
    </linearGradient>
    <radialGradient id="dwa_sw_gem" cx="42%" cy="40%" r="55%">
      <stop offset="0%" stop-color="#fffbe0"/>
      <stop offset="38%" stop-color="#fabd2f"/>
      <stop offset="80%" stop-color="#c64600"/>
      <stop offset="100%" stop-color="#701c00"/>
    </radialGradient>
  </defs>

  <!-- Hoja bastarda biselada de dos tonos: punta exacta en (6, 6) -->
  <polygon points="6,6 22,12 42,32 32,42 12,22"
           fill="url(#dwa_sw_lit)" stroke="#2b211b" stroke-width="2.8" stroke-linejoin="round"/>
  <!-- Mitad inferior sombreada (dos tonos bien marcados) -->
  <polygon points="6,6 37,37 32,42 12,22" fill="url(#dwa_sw_dark)"/>
  <!-- Arista central y filo luminoso superior -->
  <line x1="7.5" y1="7.5" x2="36.5" y2="36.5" stroke="#2b211b" stroke-width="1.2"/>
  <polyline points="8.5,7.8 21.5,13.2 40,31.7" fill="none" stroke="#fbf1c7" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>

  <!-- Guarda gótica curva con púas -->
  <path d="M 21 45 L 28.5 39.5 L 39.5 28.5 L 45 21 L 47.5 27.5 L 41 37 L 37 41 L 27.5 47.5 Z"
        fill="url(#dwa_sw_guard)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
  <line x1="25" y1="44" x2="44" y2="25" stroke="#fbf1c7" stroke-width="1.2" stroke-linecap="round"/>

  <!-- Empuñadura forrada en cuero oscuro con anillos de bronce -->
  <polygon points="38.5,43.5 43.5,38.5 53.5,48.5 48.5,53.5"
           fill="#4a3120" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
  <line x1="41" y1="45.5" x2="45.5" y2="41" stroke="#c99b4f" stroke-width="2.0" stroke-linecap="round"/>
  <line x1="44.2" y1="48.7" x2="48.7" y2="44.2" stroke="#c99b4f" stroke-width="2.0" stroke-linecap="round"/>
  <line x1="47.4" y1="51.9" x2="51.9" y2="47.4" stroke="#c99b4f" stroke-width="2.0" stroke-linecap="round"/>

  <!-- Escudo central de la guarda -->
  <polygon points="37,33.5 40.5,37 37,40.5 33.5,37" fill="#d9b366" stroke="#2b211b" stroke-width="1.6"/>

  <!-- Pomo redondo con gema ardiente -->
  <circle cx="54" cy="54" r="5.6" fill="url(#dwa_sw_guard)" stroke="#2b211b" stroke-width="2.4"/>
  <circle cx="54" cy="54" r="3.4" fill="url(#dwa_sw_gem)" stroke="#2b211b" stroke-width="1.0"/>
  <circle cx="52.8" cy="52.8" r="1.1" fill="#fffbe0"/>
"##,
    )
}

/// 2.4 DarkLord-Wood-Amber — xterm
/// Pilar gótico con puntas de lanza superiores e inferiores y runa central ardiente.
fn svg_dwa_xterm() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dwa_xt_stone" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#e3cfb0"/>
      <stop offset="48%" stop-color="#9e815c"/>
      <stop offset="100%" stop-color="#523d29"/>
    </linearGradient>
    <radialGradient id="dwa_xt_rune_glow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#fabd2f" stop-opacity="0.85"/>
      <stop offset="65%" stop-color="#c64600" stop-opacity="0.35"/>
      <stop offset="100%" stop-color="#c64600" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Puntas de lanza góticas superior e inferior -->
  <polygon points="32,3.5 36.2,11.5 27.8,11.5" fill="#ebdbb2" stroke="#2b211b" stroke-width="2.2" stroke-linejoin="round"/>
  <polygon points="32,3.5 36.2,11.5 32,11.5" fill="#7c5e3a"/>
  <polygon points="32,60.5 36.2,52.5 27.8,52.5" fill="#ebdbb2" stroke="#2b211b" stroke-width="2.2" stroke-linejoin="round"/>
  <polygon points="32,60.5 36.2,52.5 32,52.5" fill="#7c5e3a"/>

  <!-- Pilar gótico con capiteles escalonados y molduras -->
  <path d="M 17.5 10.5 L 46.5 10.5 L 44 16.5 L 40 19 L 40 45 L 44 47.5 L 46.5 53.5
           L 17.5 53.5 L 20 47.5 L 24 45 L 24 19 L 20 16.5 Z"
        fill="url(#dwa_xt_stone)" stroke="#2b211b" stroke-width="2.8" stroke-linejoin="round"/>

  <!-- Sombra lateral derecha y biseles luminosos -->
  <line x1="19.5" y1="12.5" x2="44.5" y2="12.5" stroke="#fbf1c7" stroke-width="1.5" stroke-linecap="round"/>
  <line x1="25.8" y1="19" x2="25.8" y2="45" stroke="#fbf1c7" stroke-width="1.4" stroke-linecap="round"/>
  <line x1="38.2" y1="19" x2="38.2" y2="45" stroke="#3b2819" stroke-width="1.5" stroke-linecap="round"/>
  <line x1="20.5" y1="16.2" x2="43.5" y2="16.2" stroke="#2b211b" stroke-width="1.4"/>
  <line x1="20.5" y1="47.8" x2="43.5" y2="47.8" stroke="#2b211b" stroke-width="1.4"/>

  <!-- Nicho oscuro central -->
  <rect x="27.5" y="19.5" width="9" height="25" rx="1.2" fill="#2b211b"/>
  <ellipse cx="32" cy="32" rx="6.2" ry="11.5" fill="url(#dwa_xt_rune_glow)"/>

  <!-- Runa gótica central ardiente -->
  <g fill="none" stroke-linecap="round" stroke-linejoin="round">
    <path d="M 32 21.5 L 32 42.5 M 29 25 L 35 31.5 L 29 38.5 M 35 25 L 29 31.5 L 35 38.5"
          stroke="#c64600" stroke-width="3.2"/>
    <path d="M 32 21.5 L 32 42.5 M 29.2 25.2 L 34.8 31.5 L 29.2 38.2 M 34.8 25.2 L 29.2 31.5 L 34.8 38.2"
          stroke="#fabd2f" stroke-width="1.6"/>
    <line x1="32" y1="24" x2="32" y2="40" stroke="#fffbe0" stroke-width="0.9"/>
  </g>
"##,
    )
}

/// 2.5 DarkLord-Wood-Amber — fleur
/// Cruz estrella de alabarda de 4 puntas curvadas con púas y anillo de fuego central.
fn svg_dwa_fleur() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dwa_fl_lit" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#fbf1c7"/>
      <stop offset="65%" stop-color="#d5b88c"/>
      <stop offset="100%" stop-color="#8c6d46"/>
    </linearGradient>
    <radialGradient id="dwa_fl_fire" cx="46%" cy="44%" r="54%">
      <stop offset="0%" stop-color="#fffbe0"/>
      <stop offset="38%" stop-color="#fabd2f"/>
      <stop offset="76%" stop-color="#c64600"/>
      <stop offset="100%" stop-color="#691b00"/>
    </radialGradient>
  </defs>

  <!-- 4 Púas ardientes diagonales entre los brazos de la alabarda -->
  <g stroke="#2b211b" stroke-width="2.0" stroke-linejoin="round">
    <polygon points="15,15 26,21.5 21.5,26" fill="#c64600"/>
    <polygon points="49,15 42.5,26 38,21.5" fill="#c64600"/>
    <polygon points="15,49 21.5,38 26,42.5" fill="#c64600"/>
    <polygon points="49,49 38,42.5 42.5,38" fill="#c64600"/>
  </g>
  <!-- Destellos ámbar en las púas -->
  <g stroke="#fabd2f" stroke-width="1.1" stroke-linecap="round">
    <line x1="17.5" y1="17.5" x2="22.5" y2="22.5"/>
    <line x1="46.5" y1="17.5" x2="41.5" y2="22.5"/>
    <line x1="17.5" y1="46.5" x2="22.5" y2="41.5"/>
    <line x1="46.5" y1="46.5" x2="41.5" y2="41.5"/>
  </g>

  <!-- 4 Puntas curvadas de alabarda biseladas en N, E, S, W -->
  <g transform="translate(32, 32)" stroke="#2b211b" stroke-width="2.5" stroke-linejoin="round">
    <!-- Norte -->
    <g transform="rotate(0)">
      <path d="M 0 -28 C 3.5 -19 7.2 -13 6.2 -7 L 0 -5 L -6.2 -7 C -5.5 -14 -2.2 -20 0 -28 Z" fill="url(#dwa_fl_lit)"/>
      <path d="M 0 -28 C 3.5 -19 7.2 -13 6.2 -7 L 0 -5 Z" fill="#6b4e2e"/>
    </g>
    <!-- Este -->
    <g transform="rotate(90)">
      <path d="M 0 -28 C 3.5 -19 7.2 -13 6.2 -7 L 0 -5 L -6.2 -7 C -5.5 -14 -2.2 -20 0 -28 Z" fill="url(#dwa_fl_lit)"/>
      <path d="M 0 -28 C 3.5 -19 7.2 -13 6.2 -7 L 0 -5 Z" fill="#6b4e2e"/>
    </g>
    <!-- Sur -->
    <g transform="rotate(180)">
      <path d="M 0 -28 C 3.5 -19 7.2 -13 6.2 -7 L 0 -5 L -6.2 -7 C -5.5 -14 -2.2 -20 0 -28 Z" fill="url(#dwa_fl_lit)"/>
      <path d="M 0 -28 C 3.5 -19 7.2 -13 6.2 -7 L 0 -5 Z" fill="#6b4e2e"/>
    </g>
    <!-- Oeste -->
    <g transform="rotate(270)">
      <path d="M 0 -28 C 3.5 -19 7.2 -13 6.2 -7 L 0 -5 L -6.2 -7 C -5.5 -14 -2.2 -20 0 -28 Z" fill="url(#dwa_fl_lit)"/>
      <path d="M 0 -28 C 3.5 -19 7.2 -13 6.2 -7 L 0 -5 Z" fill="#6b4e2e"/>
    </g>
  </g>

  <!-- Anillo de fuego central con núcleo luminoso -->
  <circle cx="32" cy="32" r="9.4" fill="#2b211b"/>
  <circle cx="32" cy="32" r="7.8" fill="none" stroke="#c64600" stroke-width="2.4"/>
  <circle cx="32" cy="32" r="5.6" fill="url(#dwa_fl_fire)"/>
  <circle cx="30.6" cy="30.5" r="1.5" fill="#fffbe0"/>
"##,
    )
}

// ============================================================================
// SET 3: DARKLORD-IRON-CRIMSON (#1a1614, hierro oscuro/acero claro, #cc241d, #fb4934)
// ============================================================================

/// 3.1 DarkLord-Iron-Crimson — left_ptr
/// Yelmo angular de placas remachadas, corona de púas agresivas, espada biselada dentada (punta 5,5)
/// y visera rojo láser.
fn svg_dic_left_ptr() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dic_steel_l" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#e3e0dc"/>
      <stop offset="50%" stop-color="#9c9894"/>
      <stop offset="100%" stop-color="#524e4c"/>
    </linearGradient>
    <linearGradient id="dic_iron" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#9e9a96"/>
      <stop offset="45%" stop-color="#595553"/>
      <stop offset="100%" stop-color="#2b2726"/>
    </linearGradient>
    <linearGradient id="dic_laser" x1="0" y1="0.5" x2="1" y2="0.5">
      <stop offset="0%" stop-color="#cc241d"/>
      <stop offset="50%" stop-color="#fb4934"/>
      <stop offset="100%" stop-color="#ffd5cf"/>
    </linearGradient>
    <radialGradient id="dic_laser_glow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#fb4934" stop-opacity="0.75"/>
      <stop offset="100%" stop-color="#cc241d" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Espada biselada dentada detrás del yelmo: punta exacta en (5, 5) -->
  <polygon points="5,5 15,9.5 16.5,12.5 20.5,12.5 22,15.5 27.5,17.5 17.5,27.5"
           fill="url(#dic_steel_l)" stroke="#1a1614" stroke-width="2.6" stroke-linejoin="round"/>
  <polygon points="5,5 22.5,22.5 17.5,27.5" fill="#474341"/>
  <line x1="7" y1="7" x2="21.5" y2="15" stroke="#f0ede9" stroke-width="1.3" stroke-linecap="round"/>

  <!-- Empuñadura y guarda angular de hierro abajo-derecha -->
  <line x1="45" y1="45" x2="55.5" y2="55.5" stroke="#1a1614" stroke-width="6.4" stroke-linecap="round"/>
  <line x1="45.5" y1="45.5" x2="55" y2="55" stroke="#474341" stroke-width="3.0" stroke-linecap="round"/>
  <line x1="41.5" y1="53" x2="53" y2="41.5" stroke="#1a1614" stroke-width="5.6" stroke-linecap="round"/>
  <line x1="42" y1="52.5" x2="52.5" y2="42" stroke="#9c9894" stroke-width="2.4" stroke-linecap="round"/>
  <polygon points="56.5,52.5 60,56.5 56.5,60 52.5,56.5" fill="#736e6b" stroke="#1a1614" stroke-width="2.0"/>
  <circle cx="56.5" cy="56.5" r="1.5" fill="#fb4934"/>

  <!-- Corona de púas agresivas angulares -->
  <polygon points="21.5,11 28.5,22 22,25.5" fill="#b5b1ad" stroke="#1a1614" stroke-width="2.4" stroke-linejoin="round"/>
  <polygon points="48.5,11 48,25.5 41.5,22" fill="#474341" stroke="#1a1614" stroke-width="2.4" stroke-linejoin="round"/>
  <polygon points="35,7 39.2,22 30.8,22" fill="#d4d0cc" stroke="#1a1614" stroke-width="2.4" stroke-linejoin="round"/>
  <polygon points="35,7 39.2,22 35,22" fill="#524e4c"/>
  <!-- Aletas laterales afiladas -->
  <polygon points="15.5,29 22,25.5 21.5,35" fill="#9c9894" stroke="#1a1614" stroke-width="2.2" stroke-linejoin="round"/>
  <polygon points="54.5,29 48.5,35 48,25.5" fill="#3d3938" stroke="#1a1614" stroke-width="2.2" stroke-linejoin="round"/>

  <!-- Yelmo angular de placas remachadas -->
  <path d="M 21 25
           L 35 18.5
           L 49 25
           L 51 41
           L 44.5 57
           L 37.5 53
           L 37.5 42.5
           L 35 45.5
           L 32.5 42.5
           L 32.5 53
           L 25.5 57
           L 19 41 Z"
        fill="url(#dic_iron)" stroke="#1a1614" stroke-width="2.8" stroke-linejoin="round"/>

  <!-- Faceta metálica clara izquierda y sombreada derecha -->
  <polygon points="21,25 35,18.5 35,34 21,31" fill="#a8a4a0"/>
  <path d="M 35 18.5 L 49 25 L 51 41 L 44.5 57 L 37.5 53 L 37.5 42.5 L 35 45.5 Z" fill="#2e2a29" fill-opacity="0.65"/>
  <!-- Líneas de unión de placas y biseles -->
  <polyline points="22.5,25.8 35,19.8 47.5,25.8" fill="none" stroke="#e3e0dc" stroke-width="1.4"/>
  <line x1="21.5" y1="41" x2="32.5" y2="46.5" stroke="#1a1614" stroke-width="1.4"/>
  <line x1="48.5" y1="41" x2="37.5" y2="46.5" stroke="#1a1614" stroke-width="1.4"/>

  <!-- Visera oscura y haz rojo láser -->
  <polygon points="21.8,31 35,35 48.2,31 47.2,38.8 35,41.8 22.8,38.8" fill="#1a1614"/>
  <ellipse cx="35" cy="36.2" rx="15" ry="4.5" fill="url(#dic_laser_glow)"/>
  <polygon points="23.2,32.6 35,36.2 46.8,32.6 45.2,37.4 35,39.8 24.8,37.4" fill="url(#dic_laser)"/>
  <polyline points="24.8,34.4 35,37.5 45.2,34.4" fill="none" stroke="#ffd5cf" stroke-width="1.4" stroke-linecap="round"/>

  <!-- Puente nasal de hierro -->
  <polygon points="33.4,21 35,20 36.6,21 36.6,43.8 35,45.2 33.4,43.8" fill="#c7c3bf" stroke="#1a1614" stroke-width="1.4"/>
  <polygon points="35,20 36.6,21 36.6,43.8 35,45.2" fill="#474341"/>

  <!-- Remaches de placas en mejillas y frente -->
  <g stroke="#1a1614" stroke-width="0.9">
    <circle cx="24.2" cy="44.2" r="1.4" fill="#e3e0dc"/>
    <circle cx="27.2" cy="51.2" r="1.4" fill="#c7c3bf"/>
    <circle cx="45.8" cy="44.2" r="1.4" fill="#8f8b87"/>
    <circle cx="42.8" cy="51.2" r="1.4" fill="#736e6b"/>
  </g>
"##,
    )
}

/// 3.2 DarkLord-Iron-Crimson — watch
/// Sello rúnico circular con púas de hierro concéntricas y núcleo carmesí brillante (sin llamas).
fn svg_dic_watch() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dic_w_steel" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#dedbd7"/>
      <stop offset="48%" stop-color="#7a7673"/>
      <stop offset="100%" stop-color="#2e2a29"/>
    </linearGradient>
    <radialGradient id="dic_w_core" cx="46%" cy="46%" r="54%">
      <stop offset="0%" stop-color="#ffd5cf"/>
      <stop offset="35%" stop-color="#fb4934"/>
      <stop offset="75%" stop-color="#cc241d"/>
      <stop offset="100%" stop-color="#5c0806"/>
    </radialGradient>
    <radialGradient id="dic_w_halo" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#fb4934" stop-opacity="0.85"/>
      <stop offset="65%" stop-color="#cc241d" stop-opacity="0.35"/>
      <stop offset="100%" stop-color="#cc241d" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- 8 Púas de hierro concéntricas (4 cardinales grandes + 4 diagonales) -->
  <g transform="translate(32, 32)" stroke="#1a1614" stroke-width="2.3" stroke-linejoin="round">
    <polygon points="0,-28.5 5.2,-17 -5.2,-17" fill="#c7c3bf"/>
    <polygon points="0,-28.5 5.2,-17 0,-17" fill="#524e4c"/>
    <polygon points="0,28.5 5.2,17 -5.2,17" fill="#7a7673"/>
    <polygon points="0,28.5 5.2,17 0,17" fill="#383432"/>
    <polygon points="-28.5,0 -17,-5.2 -17,5.2" fill="#c7c3bf"/>
    <polygon points="-28.5,0 -17,0 -17,5.2" fill="#524e4c"/>
    <polygon points="28.5,0 17,-5.2 17,5.2" fill="#7a7673"/>
    <polygon points="28.5,0 17,0 17,5.2" fill="#383432"/>

    <g transform="rotate(45)">
      <polygon points="0,-25 3.8,-17 -3.8,-17" fill="#9c9894"/>
      <polygon points="0,25 3.8,17 -3.8,17" fill="#4f4b49"/>
      <polygon points="-25,0 -17,-3.8 -17,3.8" fill="#9c9894"/>
      <polygon points="25,0 17,-3.8 17,3.8" fill="#4f4b49"/>
    </g>
  </g>

  <!-- Anillo de hierro biselado con remaches -->
  <circle cx="32" cy="32" r="19.5" fill="url(#dic_w_steel)" stroke="#1a1614" stroke-width="2.6"/>
  <path d="M 18.5 45.5 A 19 19 0 0 1 45.5 18.5" fill="none" stroke="#e8e5e1" stroke-width="1.3" stroke-linecap="round"/>
  <circle cx="32" cy="32" r="13.8" fill="#1a1614" stroke="#3d3938" stroke-width="1.6"/>

  <!-- Remaches alrededor del anillo de hierro -->
  <g stroke="#1a1614" stroke-width="0.9">
    <circle cx="32" cy="15.4" r="1.5" fill="#e8e5e1"/>
    <circle cx="48.6" cy="32" r="1.5" fill="#7a7673"/>
    <circle cx="32" cy="48.6" r="1.5" fill="#635f5c"/>
    <circle cx="15.4" cy="32" r="1.5" fill="#dedbd7"/>
  </g>

  <!-- Sello rúnico carmesí luminoso en el interior -->
  <circle cx="32" cy="32" r="12.5" fill="url(#dic_w_halo)"/>
  <circle cx="32" cy="32" r="10.2" fill="none" stroke="#cc241d" stroke-width="1.8"/>
  <circle cx="32" cy="32" r="7.2" fill="none" stroke="#fb4934" stroke-width="1.3" stroke-dasharray="3.2 2.2"/>
  <!-- Rayos rúnicos en cruz -->
  <g stroke="#fb4934" stroke-width="1.6" stroke-linecap="round">
    <line x1="32" y1="20.5" x2="32" y2="43.5"/>
    <line x1="20.5" y1="32" x2="43.5" y2="32"/>
  </g>
  <g stroke="#cc241d" stroke-width="1.2" stroke-linecap="round">
    <line x1="24.5" y1="24.5" x2="39.5" y2="39.5"/>
    <line x1="39.5" y1="24.5" x2="24.5" y2="39.5"/>
  </g>

  <!-- Núcleo carmesí brillante -->
  <circle cx="32" cy="32" r="5.0" fill="url(#dic_w_core)" stroke="#1a1614" stroke-width="1.0"/>
  <circle cx="30.8" cy="30.8" r="1.5" fill="#ffd5cf"/>
"##,
    )
}

/// 3.3 DarkLord-Iron-Crimson — hand2
/// Daga serrada con hoja biselada de alto contraste (punta 6,6), canal central sangrante y guarda espinosa.
fn svg_dic_hand2() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dic_dg_lit" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2efeb"/>
      <stop offset="55%" stop-color="#b5b1ad"/>
      <stop offset="100%" stop-color="#6e6a67"/>
    </linearGradient>
    <linearGradient id="dic_dg_dark" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#5c5856"/>
      <stop offset="100%" stop-color="#24201f"/>
    </linearGradient>
    <linearGradient id="dic_dg_blood" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#ffd5cf"/>
      <stop offset="40%" stop-color="#fb4934"/>
      <stop offset="100%" stop-color="#9d0006"/>
    </linearGradient>
  </defs>

  <!-- Hoja serrada de alto contraste: punta exacta en (6, 6) -->
  <path d="M 6 6
           L 17.5 10.5 L 18.8 14.5 L 24 14.2 L 25.2 18.8 L 30.5 18.8 L 31.8 23.5 L 41.5 32.5
           L 32.5 41.5
           C 23 35.5 14 26 6 6 Z"
        fill="url(#dic_dg_lit)" stroke="#1a1614" stroke-width="2.7" stroke-linejoin="round"/>
  <!-- Mitad inferior oscura (alto contraste) -->
  <path d="M 6 6 L 37 37 L 32.5 41.5 C 23 35.5 14 26 6 6 Z" fill="url(#dic_dg_dark)"/>
  <!-- Filo blanco acerado en los dientes -->
  <polyline points="8,7.2 17,11.2 18.4,15 23.5,14.8 24.8,19.4 29.8,19.5"
            fill="none" stroke="#f5f2ee" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>

  <!-- Canal central sangrante luminoso -->
  <line x1="13" y1="13" x2="34" y2="34" stroke="#1a1614" stroke-width="4.4" stroke-linecap="round"/>
  <line x1="13.5" y1="13.5" x2="33.5" y2="33.5" stroke="url(#dic_dg_blood)" stroke-width="2.4" stroke-linecap="round"/>
  <line x1="14.5" y1="14.5" x2="26" y2="26" stroke="#ffd5cf" stroke-width="0.9" stroke-linecap="round"/>

  <!-- Guarda espinosa agresiva de hierro -->
  <path d="M 22 48 L 28.5 39.5 L 39.5 28.5 L 48 22 L 45.5 30.5 L 42 36.5 L 47 40.5 L 40.5 47 L 36.5 42 L 30.5 45.5 Z"
        fill="#6e6a67" stroke="#1a1614" stroke-width="2.5" stroke-linejoin="round"/>
  <line x1="26" y1="44" x2="44" y2="26" stroke="#dedbd7" stroke-width="1.2" stroke-linecap="round"/>

  <!-- Empuñadura de hierro con cordón carmesí -->
  <polygon points="39.5,44.5 44.5,39.5 54,49 49,54" fill="#2e2a29" stroke="#1a1614" stroke-width="2.5" stroke-linejoin="round"/>
  <line x1="42" y1="46.2" x2="46.2" y2="42" stroke="#cc241d" stroke-width="2.0" stroke-linecap="round"/>
  <line x1="45.2" y1="49.4" x2="49.4" y2="45.2" stroke="#cc241d" stroke-width="2.0" stroke-linecap="round"/>
  <line x1="48.4" y1="52.6" x2="52.6" y2="48.4" stroke="#cc241d" stroke-width="2.0" stroke-linecap="round"/>

  <!-- Pomo espinoso con remache carmesí -->
  <polygon points="55,48.5 60.5,55 55,60.5 48.5,55" fill="#8f8b87" stroke="#1a1614" stroke-width="2.2" stroke-linejoin="round"/>
  <polygon points="55,48.5 60.5,55 55,60.5 55,55" fill="#3d3938"/>
  <circle cx="54.5" cy="54.5" r="2.0" fill="#fb4934" stroke="#1a1614" stroke-width="0.9"/>
"##,
    )
}

/// 3.4 DarkLord-Iron-Crimson — xterm
/// Columna de hierro gótica con ganchos asimétricos, remaches y grieta carmesí luminosa.
fn svg_dic_xterm() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dic_xt_iron" x1="0" y1="0" x2="1" y2="0.3">
      <stop offset="0%" stop-color="#c7c3bf"/>
      <stop offset="48%" stop-color="#696563"/>
      <stop offset="100%" stop-color="#2b2726"/>
    </linearGradient>
    <radialGradient id="dic_xt_glow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#fb4934" stop-opacity="0.8"/>
      <stop offset="65%" stop-color="#cc241d" stop-opacity="0.3"/>
      <stop offset="100%" stop-color="#cc241d" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Columna de hierro gótica con ganchos superiores asimétricos y base dentada -->
  <path d="M 14 14
           C 17 7.5 24 8.5 28.5 11
           L 32 6.5
           L 36 11
           C 42 7 49 9 50.5 16.5
           L 45.5 22
           C 45 17.5 42 16 38.5 17.5
           L 38 45
           L 43.5 50.5
           L 41 56
           L 35 53
           L 32 58.5
           L 28.5 52.5
           L 21.5 55.5
           L 20.5 48.5
           L 26 45
           L 25.5 17.5
           C 22 16 19.5 18 18 22.5 Z"
        fill="url(#dic_xt_iron)" stroke="#1a1614" stroke-width="2.7" stroke-linejoin="round"/>

  <!-- Sombreado biselado derecho y arista brillante izquierda -->
  <path d="M 32 6.5 L 36 11 C 42 7 49 9 50.5 16.5 L 45.5 22 C 45 17.5 42 16 38.5 17.5 L 38 45 L 43.5 50.5 L 41 56 L 35 53 L 32 58.5 Z"
        fill="#24201f" fill-opacity="0.52"/>
  <polyline points="17,13.5 23,11 28.5,12.8 32,8.5" fill="none" stroke="#ebe8e4" stroke-width="1.4" stroke-linecap="round"/>
  <line x1="27.2" y1="18" x2="27.4" y2="44.5" stroke="#dedbd7" stroke-width="1.3" stroke-linecap="round"/>

  <!-- Remaches de hierro -->
  <g stroke="#1a1614" stroke-width="0.9">
    <circle cx="22.5" cy="14" r="1.4" fill="#ebe8e4"/>
    <circle cx="42.5" cy="13.5" r="1.4" fill="#8f8b87"/>
    <circle cx="25.5" cy="49.5" r="1.4" fill="#c7c3bf"/>
    <circle cx="38.5" cy="50.5" r="1.4" fill="#736e6b"/>
  </g>

  <!-- Resplandor y grieta carmesí luminosa vertical -->
  <ellipse cx="32" cy="33" rx="6.5" ry="15" fill="url(#dic_xt_glow)"/>
  <polyline points="32,14.5 30.2,21 33.8,26.5 30.5,33.5 33.6,40 31.2,46.5 32,52.5"
            fill="none" stroke="#1a1614" stroke-width="4.4" stroke-linecap="round" stroke-linejoin="round"/>
  <polyline points="32,14.5 30.2,21 33.8,26.5 30.5,33.5 33.6,40 31.2,46.5 32,52.5"
            fill="none" stroke="#cc241d" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>
  <polyline points="32,16 30.4,21 33.5,26.5 30.8,33.5 33.3,40 31.4,46.2 32,51"
            fill="none" stroke="#fb4934" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round"/>
  <polyline points="30.6,21 33.2,26.5 31.0,33.5 33.0,39.5"
            fill="none" stroke="#ffd5cf" stroke-width="0.7" stroke-linecap="round" stroke-linejoin="round"/>
"##,
    )
}

/// 3.5 DarkLord-Iron-Crimson — fleur
/// Shuriken de 4 cuchillas de hierro biseladas con rubí carmesí incrustado.
fn svg_dic_fleur() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dic_sh_lit" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f0ede9"/>
      <stop offset="55%" stop-color="#a8a4a0"/>
      <stop offset="100%" stop-color="#5e5a58"/>
    </linearGradient>
    <radialGradient id="dic_sh_ruby" cx="42%" cy="38%" r="58%">
      <stop offset="0%" stop-color="#ffd5cf"/>
      <stop offset="32%" stop-color="#fb4934"/>
      <stop offset="72%" stop-color="#cc241d"/>
      <stop offset="100%" stop-color="#590605"/>
    </radialGradient>
  </defs>

  <!-- 4 Cuchillas curvas de shuriken biseladas (alto contraste) -->
  <g transform="translate(32, 32)" stroke="#1a1614" stroke-width="2.5" stroke-linejoin="round">
    <g transform="rotate(0)">
      <path d="M 0 -27.5 C 5.8 -20.5 7.8 -13.5 4.8 -6.5 L 0 -5 L -7.8 -7.5 C -4.4 -13.5 -2.6 -19.5 0 -27.5 Z"
            fill="url(#dic_sh_lit)"/>
      <path d="M 0 -27.5 C 5.8 -20.5 7.8 -13.5 4.8 -6.5 L 0 -5 Z" fill="#524e4c"/>
      <path d="M -0.4 -24.5 C -2.5 -18.5 -4.2 -13.5 -6.2 -9" fill="none" stroke="#f5f2ee" stroke-width="1.2" stroke-linecap="round"/>
    </g>
    <g transform="rotate(90)">
      <path d="M 0 -27.5 C 5.8 -20.5 7.8 -13.5 4.8 -6.5 L 0 -5 L -7.8 -7.5 C -4.4 -13.5 -2.6 -19.5 0 -27.5 Z"
            fill="url(#dic_sh_lit)"/>
      <path d="M 0 -27.5 C 5.8 -20.5 7.8 -13.5 4.8 -6.5 L 0 -5 Z" fill="#524e4c"/>
      <path d="M -0.4 -24.5 C -2.5 -18.5 -4.2 -13.5 -6.2 -9" fill="none" stroke="#f5f2ee" stroke-width="1.2" stroke-linecap="round"/>
    </g>
    <g transform="rotate(180)">
      <path d="M 0 -27.5 C 5.8 -20.5 7.8 -13.5 4.8 -6.5 L 0 -5 L -7.8 -7.5 C -4.4 -13.5 -2.6 -19.5 0 -27.5 Z"
            fill="url(#dic_sh_lit)"/>
      <path d="M 0 -27.5 C 5.8 -20.5 7.8 -13.5 4.8 -6.5 L 0 -5 Z" fill="#524e4c"/>
      <path d="M -0.4 -24.5 C -2.5 -18.5 -4.2 -13.5 -6.2 -9" fill="none" stroke="#f5f2ee" stroke-width="1.2" stroke-linecap="round"/>
    </g>
    <g transform="rotate(270)">
      <path d="M 0 -27.5 C 5.8 -20.5 7.8 -13.5 4.8 -6.5 L 0 -5 L -7.8 -7.5 C -4.4 -13.5 -2.6 -19.5 0 -27.5 Z"
            fill="url(#dic_sh_lit)"/>
      <path d="M 0 -27.5 C 5.8 -20.5 7.8 -13.5 4.8 -6.5 L 0 -5 Z" fill="#524e4c"/>
      <path d="M -0.4 -24.5 C -2.5 -18.5 -4.2 -13.5 -6.2 -9" fill="none" stroke="#f5f2ee" stroke-width="1.2" stroke-linecap="round"/>
    </g>
  </g>

  <!-- Anillo de engaste metálico con 4 micro-remaches -->
  <circle cx="32" cy="32" r="9.6" fill="#5e5a58" stroke="#1a1614" stroke-width="2.4"/>
  <circle cx="25.8" cy="25.8" r="1.1" fill="#dedbd7"/>
  <circle cx="38.2" cy="25.8" r="1.1" fill="#9c9894"/>
  <circle cx="25.8" cy="38.2" r="1.1" fill="#9c9894"/>
  <circle cx="38.2" cy="38.2" r="1.1" fill="#423e3c"/>

  <!-- Rubí carmesí incrustado en el centro -->
  <circle cx="32" cy="32" r="6.2" fill="#1a1614"/>
  <circle cx="32" cy="32" r="5.2" fill="url(#dic_sh_ruby)"/>
  <circle cx="30.2" cy="30.0" r="1.6" fill="#ffd5cf"/>
"##,
    )
}

// ============================================================================
// SET 4: MECHANICUS-BRONZE-EMERALD (#1e1b16, bronce #d79921, jade #8ec07c, esmeralda #b8bb26)
// ============================================================================

/// 4.1 Mechanicus-Bronze-Emerald — left_ptr
/// Servo-Skull de bronce con medio engranaje biónico asimétrico (punta en 5,5),
/// cables de plasma verde y lente óptica esmeralda.
fn svg_mbe_left_ptr() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mbe_bronze" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2cc60"/>
      <stop offset="48%" stop-color="#d79921"/>
      <stop offset="100%" stop-color="#694a0e"/>
    </linearGradient>
    <linearGradient id="mbe_skull" x1="0.1" y1="0.1" x2="0.9" y2="0.9">
      <stop offset="0%" stop-color="#efe3be"/>
      <stop offset="42%" stop-color="#c9b478"/>
      <stop offset="80%" stop-color="#967d46"/>
      <stop offset="100%" stop-color="#5c4a24"/>
    </linearGradient>
    <radialGradient id="mbe_lens" cx="42%" cy="40%" r="55%">
      <stop offset="0%" stop-color="#f0ffcf"/>
      <stop offset="35%" stop-color="#b8bb26"/>
      <stop offset="72%" stop-color="#56c76e"/>
      <stop offset="100%" stop-color="#1f5932"/>
    </radialGradient>
    <radialGradient id="mbe_halo" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#8ec07c" stop-opacity="0.8"/>
      <stop offset="100%" stop-color="#427b58" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Punta-diente biónica superior-izquierda del medio engranaje hacia (5, 5) -->
  <polygon points="5,5 25,13 13,25" fill="url(#mbe_bronze)" stroke="#1e1b16" stroke-width="2.6" stroke-linejoin="round"/>
  <polygon points="5,5 19,19 13,25" fill="#694a0e"/>
  <line x1="6.8" y1="6.8" x2="21" y2="13.5" stroke="#f5dfa0" stroke-width="1.3" stroke-linecap="round"/>

  <!-- Medio engranaje biónico asimétrico (solo cuadrante superior-izquierdo) -->
  <g transform="translate(29, 30)" stroke="#1e1b16" stroke-width="2.3" stroke-linejoin="round">
    <rect x="-3.8" y="-23.5" width="7.6" height="12" rx="1.2" fill="url(#mbe_bronze)" transform="rotate(-15)"/>
    <rect x="-3.8" y="-23.5" width="7.6" height="12" rx="1.2" fill="url(#mbe_bronze)" transform="rotate(-55)"/>
    <rect x="-3.8" y="-23.5" width="7.6" height="12" rx="1.2" fill="url(#mbe_bronze)" transform="rotate(-95)"/>
    <rect x="-3.8" y="-23.5" width="7.6" height="12" rx="1.2" fill="url(#mbe_bronze)" transform="rotate(-135)"/>
    <path d="M -18.5 7 A 19 19 0 0 1 6 -18.5 L 3 -10 A 10.5 10.5 0 0 0 -10 3 Z" fill="url(#mbe_bronze)"/>
    <path d="M -15.5 5 A 16 16 0 0 1 4.5 -15.5" fill="none" stroke="#f5dfa0" stroke-width="1.2" stroke-linecap="round"/>
  </g>

  <!-- Cráneo Servo-Skull de bronce antiguo -->
  <path d="M 35 17
           C 45 17 51 23.5 51 33
           C 51 38.8 48.2 42.8 45.2 44.8
           L 43.8 54.8
           C 43.8 57.2 40.2 58.8 35 58.8
           C 29.8 58.8 26.2 57.2 26.2 54.8
           L 24.8 44.8
           C 21.8 42.8 19 38.8 19 33
           C 19 23.5 25 17 35 17 Z"
        fill="url(#mbe_skull)" stroke="#1e1b16" stroke-width="2.8" stroke-linejoin="round"/>

  <!-- Placa biónica de bronce en sien derecha -->
  <path d="M 43 20.5 L 50 25 L 50.5 36.5 L 44.5 36 Z" fill="url(#mbe_bronze)" stroke="#1e1b16" stroke-width="1.8" stroke-linejoin="round"/>
  <circle cx="47.2" cy="26.5" r="1.3" fill="#f2cc60" stroke="#1e1b16" stroke-width="0.8"/>
  <circle cx="47.5" cy="32.5" r="1.3" fill="#8ec07c" stroke="#1e1b16" stroke-width="0.8"/>

  <!-- Cables de plasma verde en arco por el lateral derecho -->
  <path d="M 44 19 C 53 15 58 22 54.5 32.5 C 53.5 36.5 50 39 46.5 39.5"
        fill="none" stroke="#1e1b16" stroke-width="5.2" stroke-linecap="round"/>
  <path d="M 44 19 C 53 15 58 22 54.5 32.5 C 53.5 36.5 50 39 46.5 39.5"
        fill="none" stroke="#56c76e" stroke-width="2.6" stroke-linecap="round"/>
  <path d="M 45.5 18.6 C 52.5 16 56.5 22 53.8 31.5"
        fill="none" stroke="#d8ff9e" stroke-width="1.0" stroke-linecap="round"/>
  <!-- Anillos metálicos sobre el cable de plasma -->
  <circle cx="48.5" cy="17.2" r="1.8" fill="#d79921" stroke="#1e1b16" stroke-width="1.0"/>
  <circle cx="55.2" cy="29.5" r="1.8" fill="#d79921" stroke="#1e1b16" stroke-width="1.0"/>

  <!-- Brillo biselado y micro-grieta craneal -->
  <path d="M 21.8 31.5 C 21.8 24 27 19.2 35 19.2 C 38 19.2 40.5 20 42.5 21.5"
        fill="none" stroke="#f7edd0" stroke-width="1.5" stroke-linecap="round"/>
  <polyline points="32.5,17.8 34.2,23.2 32.5,26.8" fill="none" stroke="#1e1b16" stroke-width="1.2" stroke-linecap="round"/>

  <!-- Ojo izquierdo recedido y lente óptica biónica derecha esmeralda -->
  <circle cx="29" cy="36.2" r="4.8" fill="#1e1b16"/>
  <circle cx="41.2" cy="36.2" r="6.2" fill="url(#mbe_bronze)" stroke="#1e1b16" stroke-width="1.6"/>
  <circle cx="41.2" cy="36.2" r="4.5" fill="#1e1b16"/>

  <circle cx="29" cy="36.2" r="6.2" fill="url(#mbe_halo)"/>
  <circle cx="41.2" cy="36.2" r="7.2" fill="url(#mbe_halo)"/>
  <circle cx="29" cy="36.2" r="3.2" fill="url(#mbe_lens)"/>
  <circle cx="41.2" cy="36.2" r="3.7" fill="url(#mbe_lens)"/>
  <circle cx="28.0" cy="35.2" r="1.0" fill="#f0ffcf"/>
  <circle cx="40.0" cy="35.0" r="1.2" fill="#f0ffcf"/>

  <!-- Cavidad nasal y dentadura de bronce envejecido -->
  <polygon points="35,39.5 32.4,45.2 35,44.2 37.6,45.2" fill="#1e1b16"/>
  <rect x="28" y="48.5" width="14" height="8.0" rx="1.6" fill="#c9b478" stroke="#1e1b16" stroke-width="1.8"/>
  <rect x="35" y="48.5" width="7" height="8.0" rx="1.0" fill="#8f7742"/>
  <line x1="28" y1="52.5" x2="42" y2="52.5" stroke="#1e1b16" stroke-width="1.2"/>
  <line x1="31.5" y1="48.5" x2="31.5" y2="56.5" stroke="#1e1b16" stroke-width="1.4"/>
  <line x1="35" y1="48.5" x2="35" y2="56.5" stroke="#1e1b16" stroke-width="1.5"/>
  <line x1="38.5" y1="48.5" x2="38.5" y2="56.5" stroke="#1e1b16" stroke-width="1.4"/>
"##,
    )
}

/// 4.2 Mechanicus-Bronze-Emerald — watch
/// Bobina de plasma de 3 arcos de bronce con núcleo de radiación verde brillante y arcos eléctricos.
fn svg_mbe_watch() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mbe_w_bronze" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2cc60"/>
      <stop offset="48%" stop-color="#d79921"/>
      <stop offset="100%" stop-color="#61440d"/>
    </linearGradient>
    <radialGradient id="mbe_w_plasma" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#f4ffdb"/>
      <stop offset="28%" stop-color="#b8bb26"/>
      <stop offset="58%" stop-color="#56c76e" stop-opacity="0.85"/>
      <stop offset="85%" stop-color="#427b58" stop-opacity="0.35"/>
      <stop offset="100%" stop-color="#427b58" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Campo oscuro circular de fondo para contraste -->
  <circle cx="32" cy="32" r="21" fill="#1e1b16" fill-opacity="0.88"/>

  <!-- Halo de radiación verde esmeralda -->
  <circle cx="32" cy="32" r="20" fill="url(#mbe_w_plasma)"/>

  <!-- 3 Arcos de contención de bronce a 120° con emisores -->
  <g transform="translate(32, 32)">
    <g transform="rotate(0)">
      <path d="M -14.2 -16.2 A 21.5 21.5 0 0 1 14.2 -16.2" fill="none" stroke="#1e1b16" stroke-width="7.6" stroke-linecap="round"/>
      <path d="M -14.2 -16.2 A 21.5 21.5 0 0 1 14.2 -16.2" fill="none" stroke="url(#mbe_w_bronze)" stroke-width="4.4" stroke-linecap="round"/>
      <path d="M -12.0 -17.4 A 21.5 21.5 0 0 1 12.0 -17.4" fill="none" stroke="#f5dfa0" stroke-width="1.2" stroke-linecap="round"/>
      <rect x="-3.4" y="-26.5" width="6.8" height="10" rx="1.4" fill="url(#mbe_w_bronze)" stroke="#1e1b16" stroke-width="2.0"/>
      <circle cx="0" cy="-16.5" r="2.2" fill="#8ec07c" stroke="#1e1b16" stroke-width="1.1"/>
    </g>
    <g transform="rotate(120)">
      <path d="M -14.2 -16.2 A 21.5 21.5 0 0 1 14.2 -16.2" fill="none" stroke="#1e1b16" stroke-width="7.6" stroke-linecap="round"/>
      <path d="M -14.2 -16.2 A 21.5 21.5 0 0 1 14.2 -16.2" fill="none" stroke="url(#mbe_w_bronze)" stroke-width="4.4" stroke-linecap="round"/>
      <path d="M -12.0 -17.4 A 21.5 21.5 0 0 1 12.0 -17.4" fill="none" stroke="#f5dfa0" stroke-width="1.1" stroke-linecap="round"/>
      <rect x="-3.4" y="-26.5" width="6.8" height="10" rx="1.4" fill="url(#mbe_w_bronze)" stroke="#1e1b16" stroke-width="2.0"/>
      <circle cx="0" cy="-16.5" r="2.2" fill="#8ec07c" stroke="#1e1b16" stroke-width="1.1"/>
    </g>
    <g transform="rotate(240)">
      <path d="M -14.2 -16.2 A 21.5 21.5 0 0 1 14.2 -16.2" fill="none" stroke="#1e1b16" stroke-width="7.6" stroke-linecap="round"/>
      <path d="M -14.2 -16.2 A 21.5 21.5 0 0 1 14.2 -16.2" fill="none" stroke="url(#mbe_w_bronze)" stroke-width="4.4" stroke-linecap="round"/>
      <path d="M -12.0 -17.4 A 21.5 21.5 0 0 1 12.0 -17.4" fill="none" stroke="#f5dfa0" stroke-width="1.1" stroke-linecap="round"/>
      <rect x="-3.4" y="-26.5" width="6.8" height="10" rx="1.4" fill="url(#mbe_w_bronze)" stroke="#1e1b16" stroke-width="2.0"/>
      <circle cx="0" cy="-16.5" r="2.2" fill="#8ec07c" stroke="#1e1b16" stroke-width="1.1"/>
    </g>
  </g>

  <!-- Arcos eléctricos de plasma verde saltando del núcleo a los 3 emisores -->
  <g fill="none" stroke-linecap="round" stroke-linejoin="round">
    <polyline points="32,32 30,25.5 34,21.5 32,15.5" stroke="#56c76e" stroke-width="3.0"/>
    <polyline points="32,32 30,25.5 34,21.5 32,15.5" stroke="#f0ffcf" stroke-width="1.2"/>

    <polyline points="32,32 37.5,33.5 40.5,38 46.2,40.2" stroke="#56c76e" stroke-width="3.0"/>
    <polyline points="32,32 37.5,33.5 40.5,38 46.2,40.2" stroke="#f0ffcf" stroke-width="1.2"/>

    <polyline points="32,32 27.5,35.5 23.5,36 17.8,40.2" stroke="#56c76e" stroke-width="3.0"/>
    <polyline points="32,32 27.5,35.5 23.5,36 17.8,40.2" stroke="#f0ffcf" stroke-width="1.2"/>
  </g>

  <!-- Núcleo de radiación verde brillante -->
  <circle cx="32" cy="32" r="7.4" fill="#56c76e" stroke="#1e1b16" stroke-width="1.2"/>
  <circle cx="32" cy="32" r="4.8" fill="#b8bb26"/>
  <circle cx="32" cy="32" r="2.6" fill="#f4ffdb"/>
"##,
    )
}

/// 4.3 Mechanicus-Bronze-Emerald — hand2
/// Ocular biónico hexagonal de bronce con diafragma mecánico y núcleo esmeralda.
fn svg_mbe_hand2() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mbe_h_bronze" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2cc60"/>
      <stop offset="48%" stop-color="#c98e20"/>
      <stop offset="100%" stop-color="#5e410d"/>
    </linearGradient>
    <linearGradient id="mbe_h_blade" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#6b7365"/>
      <stop offset="100%" stop-color="#2c332b"/>
    </linearGradient>
    <radialGradient id="mbe_h_core" cx="44%" cy="42%" r="55%">
      <stop offset="0%" stop-color="#f4ffdb"/>
      <stop offset="35%" stop-color="#b8bb26"/>
      <stop offset="72%" stop-color="#56c76e"/>
      <stop offset="100%" stop-color="#1d522e"/>
    </radialGradient>
  </defs>

  <!-- Carcasa hexagonal de bronce biselada -->
  <polygon points="32,5 55.4,18.5 55.4,45.5 32,59 8.6,45.5 8.6,18.5"
           fill="url(#mbe_h_bronze)" stroke="#1e1b16" stroke-width="2.8" stroke-linejoin="round"/>
  <!-- Bisel superior-izquierdo luminoso -->
  <polyline points="11,43.5 11,19.8 32,7.6 53,19.8" fill="none" stroke="#f7e3a1" stroke-width="1.5" stroke-linejoin="round"/>
  <!-- 6 Remaches en los vértices del hexágono -->
  <g stroke="#1e1b16" stroke-width="0.9">
    <circle cx="32" cy="10.2" r="1.5" fill="#f7e3a1"/>
    <circle cx="50.8" cy="21.1" r="1.5" fill="#d79921"/>
    <circle cx="50.8" cy="42.9" r="1.5" fill="#8c6214"/>
    <circle cx="32" cy="53.8" r="1.5" fill="#8c6214"/>
    <circle cx="13.2" cy="42.9" r="1.5" fill="#d79921"/>
    <circle cx="13.2" cy="21.1" r="1.5" fill="#f7e3a1"/>
  </g>

  <!-- Aro óptico luminoso de jade/esmeralda -->
  <circle cx="32" cy="32" r="17.8" fill="#1e1b16" stroke="#4a330a" stroke-width="2.0"/>
  <circle cx="32" cy="32" r="15.8" fill="none" stroke="#8ec07c" stroke-width="2.6"/>
  <circle cx="32" cy="32" r="14.2" fill="#1e1b16"/>

  <!-- Diafragma mecánico de 6 láminas en espiral -->
  <g transform="translate(32, 32)" stroke="#1e1b16" stroke-width="1.5" stroke-linejoin="round">
    <path d="M 0 -13.6 A 13.6 13.6 0 0 1 11.8 -6.8 L 4.5 -2.2 L -1.5 -5.8 Z" fill="url(#mbe_h_blade)"/>
    <path d="M 0 -13.6 A 13.6 13.6 0 0 1 11.8 -6.8 L 4.5 -2.2 L -1.5 -5.8 Z" fill="url(#mbe_h_blade)" transform="rotate(60)"/>
    <path d="M 0 -13.6 A 13.6 13.6 0 0 1 11.8 -6.8 L 4.5 -2.2 L -1.5 -5.8 Z" fill="url(#mbe_h_blade)" transform="rotate(120)"/>
    <path d="M 0 -13.6 A 13.6 13.6 0 0 1 11.8 -6.8 L 4.5 -2.2 L -1.5 -5.8 Z" fill="url(#mbe_h_blade)" transform="rotate(180)"/>
    <path d="M 0 -13.6 A 13.6 13.6 0 0 1 11.8 -6.8 L 4.5 -2.2 L -1.5 -5.8 Z" fill="url(#mbe_h_blade)" transform="rotate(240)"/>
    <path d="M 0 -13.6 A 13.6 13.6 0 0 1 11.8 -6.8 L 4.5 -2.2 L -1.5 -5.8 Z" fill="url(#mbe_h_blade)" transform="rotate(300)"/>
  </g>

  <!-- Núcleo óptico esmeralda en el centro -->
  <circle cx="32" cy="32" r="6.8" fill="#1e1b16"/>
  <circle cx="32" cy="32" r="5.6" fill="url(#mbe_h_core)"/>
  <circle cx="30.4" cy="30.2" r="1.7" fill="#f4ffdb"/>
"##,
    )
}

/// 4.4 Mechanicus-Bronze-Emerald — xterm
/// Tubo de vacío de bronce con bobinado de cobre visible y plasma verde interno.
fn svg_mbe_xterm() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mbe_xt_bronze" x1="0" y1="0" x2="1" y2="0.2">
      <stop offset="0%" stop-color="#f2cc60"/>
      <stop offset="45%" stop-color="#c98e20"/>
      <stop offset="100%" stop-color="#593d0b"/>
    </linearGradient>
    <linearGradient id="mbe_xt_glass" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#2c5e3a"/>
      <stop offset="30%" stop-color="#8ec07c"/>
      <stop offset="55%" stop-color="#b8bb26"/>
      <stop offset="85%" stop-color="#427b58"/>
      <stop offset="100%" stop-color="#1e3d28"/>
    </linearGradient>
    <radialGradient id="mbe_xt_plasma" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#f4ffdb" stop-opacity="0.95"/>
      <stop offset="45%" stop-color="#8ec07c" stop-opacity="0.8"/>
      <stop offset="100%" stop-color="#2c5e3a" stop-opacity="0.1"/>
    </radialGradient>
  </defs>

  <!-- Terminal superior e inferior del tubo de vacío -->
  <rect x="29.5" y="4.5" width="5" height="5" rx="1.2" fill="url(#mbe_xt_bronze)" stroke="#1e1b16" stroke-width="2.0"/>
  <rect x="27" y="54.5" width="10" height="5" rx="1.2" fill="url(#mbe_xt_bronze)" stroke="#1e1b16" stroke-width="2.0"/>

  <!-- Cámara cilíndrica de vidrio con plasma verde interno -->
  <rect x="20.5" y="16" width="23" height="32" rx="4" fill="url(#mbe_xt_glass)" stroke="#1e1b16" stroke-width="2.6"/>
  <ellipse cx="32" cy="32" rx="9" ry="13.5" fill="url(#mbe_xt_plasma)"/>

  <!-- Bobinado de cobre interno visible -->
  <path d="M 32 18.5 L 26.5 21.5 L 37.5 24.5 L 26.5 27.5 L 37.5 30.5 L 26.5 33.5 L 37.5 36.5 L 26.5 39.5 L 37.5 42.5 L 32 45.5"
        fill="none" stroke="#1e1b16" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M 32 18.5 L 26.5 21.5 L 37.5 24.5 L 26.5 27.5 L 37.5 30.5 L 26.5 33.5 L 37.5 36.5 L 26.5 39.5 L 37.5 42.5 L 32 45.5"
        fill="none" stroke="#d79921" stroke-width="2.0" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M 31.5 19 L 27.2 21.5 L 36.8 24.5 L 27.2 27.5 L 36.8 30.5 L 27.2 33.5 L 36.8 36.5 L 27.2 39.5 L 36.8 42.5"
        fill="none" stroke="#f7e3a1" stroke-width="0.7" stroke-linecap="round" stroke-linejoin="round"/>

  <!-- Reflejo vertical especular del vidrio -->
  <line x1="23.8" y1="20" x2="23.8" y2="44" stroke="#f4ffdb" stroke-width="1.6" stroke-opacity="0.7" stroke-linecap="round"/>

  <!-- Varillas externas de soporte lateral de bronce -->
  <rect x="17.2" y="17.5" width="3.2" height="29" rx="1" fill="url(#mbe_xt_bronze)" stroke="#1e1b16" stroke-width="1.6"/>
  <rect x="43.6" y="17.5" width="3.2" height="29" rx="1" fill="url(#mbe_xt_bronze)" stroke="#1e1b16" stroke-width="1.6"/>

  <!-- Tapa superior abovedada de bronce -->
  <path d="M 20.5 17.5 C 20.5 10.5 25 8 32 8 C 39 8 43.5 10.5 43.5 17.5 Z"
        fill="url(#mbe_xt_bronze)" stroke="#1e1b16" stroke-width="2.5" stroke-linejoin="round"/>
  <rect x="18" y="14.8" width="28" height="4.2" rx="1.4" fill="url(#mbe_xt_bronze)" stroke="#1e1b16" stroke-width="2.0"/>

  <!-- Base escalonada de bronce -->
  <rect x="18" y="45" width="28" height="4.2" rx="1.4" fill="url(#mbe_xt_bronze)" stroke="#1e1b16" stroke-width="2.0"/>
  <rect x="20.5" y="49.2" width="23" height="6.2" rx="1.6" fill="url(#mbe_xt_bronze)" stroke="#1e1b16" stroke-width="2.2"/>
  <line x1="21.5" y1="16.4" x2="42.5" y2="16.4" stroke="#f7e3a1" stroke-width="1.0" stroke-linecap="round"/>
  <line x1="21.5" y1="46.6" x2="42.5" y2="46.6" stroke="#f7e3a1" stroke-width="1.0" stroke-linecap="round"/>
"##,
    )
}

/// 4.5 Mechanicus-Bronze-Emerald — fleur
/// Cruz vectorial de circuitos con flechas de bronce, placas hexagonales y nodo de plasma verde.
fn svg_mbe_fleur() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mbe_fl_bronze" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2cc60"/>
      <stop offset="48%" stop-color="#c98e20"/>
      <stop offset="100%" stop-color="#5e410d"/>
    </linearGradient>
    <radialGradient id="mbe_fl_orb" cx="42%" cy="40%" r="55%">
      <stop offset="0%" stop-color="#f4ffdb"/>
      <stop offset="35%" stop-color="#b8bb26"/>
      <stop offset="72%" stop-color="#56c76e"/>
      <stop offset="100%" stop-color="#1e5932"/>
    </radialGradient>
  </defs>

  <!-- 4 Placas hexagonales diagonales de circuito -->
  <g stroke="#1e1b16" stroke-width="2.1" stroke-linejoin="round">
    <polygon points="18,15.5 23.5,15.5 26,20.5 23.5,25.5 18,25.5 15.5,20.5" fill="url(#mbe_fl_bronze)"/>
    <polygon points="40.5,15.5 46,15.5 48.5,20.5 46,25.5 40.5,25.5 38,20.5" fill="url(#mbe_fl_bronze)"/>
    <polygon points="18,38.5 23.5,38.5 26,43.5 23.5,48.5 18,48.5 15.5,43.5" fill="url(#mbe_fl_bronze)"/>
    <polygon points="40.5,38.5 46,38.5 48.5,43.5 46,48.5 40.5,48.5 38,43.5" fill="url(#mbe_fl_bronze)"/>
  </g>
  <!-- Micro-nodos esmeralda en cada placa hexagonal -->
  <g stroke="#1e1b16" stroke-width="0.8">
    <circle cx="20.8" cy="20.5" r="1.8" fill="#8ec07c"/>
    <circle cx="43.2" cy="20.5" r="1.8" fill="#8ec07c"/>
    <circle cx="20.8" cy="43.5" r="1.8" fill="#8ec07c"/>
    <circle cx="43.2" cy="43.5" r="1.8" fill="#8ec07c"/>
  </g>

  <!-- Cruz vectorial con 4 flechas de bronce (N, S, E, W) -->
  <polygon points="32,4.5 41.2,16.5 36.2,16.5 36.2,27.8 47.5,27.8 47.5,22.8 59.5,32 47.5,41.2 47.5,36.2 36.2,36.2 36.2,47.5 41.2,47.5 32,59.5 22.8,47.5 27.8,47.5 27.8,36.2 16.5,36.2 16.5,41.2 4.5,32 16.5,22.8 16.5,27.8 27.8,27.8 27.8,16.5 22.8,16.5"
           fill="url(#mbe_fl_bronze)" stroke="#1e1b16" stroke-width="2.6" stroke-linejoin="round"/>

  <!-- Sombreado biselado en las caras inferiores/derechas de las flechas -->
  <polygon points="32,4.5 41.2,16.5 36.2,16.5 36.2,27.8 32,27.8" fill="#6b4a10" fill-opacity="0.5"/>
  <polygon points="32,36.2 36.2,36.2 36.2,47.5 41.2,47.5 32,59.5" fill="#6b4a10" fill-opacity="0.5"/>
  <polygon points="4.5,32 16.5,41.2 16.5,36.2 27.8,36.2 27.8,32" fill="#6b4a10" fill-opacity="0.5"/>
  <polygon points="36.2,32 59.5,32 47.5,41.2 47.5,36.2 36.2,36.2" fill="#6b4a10" fill-opacity="0.5"/>

  <!-- Trazos luminosos de circuito verde sobre los 4 brazos -->
  <g stroke="#1e1b16" stroke-width="3.2" stroke-linecap="round">
    <line x1="32" y1="11.5" x2="32" y2="23"/>
    <line x1="32" y1="41" x2="32" y2="52.5"/>
    <line x1="11.5" y1="32" x2="23" y2="32"/>
    <line x1="41" y1="32" x2="52.5" y2="32"/>
  </g>
  <g stroke="#b8bb26" stroke-width="1.6" stroke-linecap="round">
    <line x1="32" y1="11.5" x2="32" y2="23"/>
    <line x1="32" y1="41" x2="32" y2="52.5"/>
    <line x1="11.5" y1="32" x2="23" y2="32"/>
    <line x1="41" y1="32" x2="52.5" y2="32"/>
  </g>

  <!-- Engaste octogonal y nodo central de plasma verde -->
  <polygon points="32,22.2 39,25 41.8,32 39,39 32,41.8 25,39 22.2,32 25,25"
           fill="url(#mbe_fl_bronze)" stroke="#1e1b16" stroke-width="2.2" stroke-linejoin="round"/>
  <circle cx="32" cy="32" r="6.4" fill="#1e1b16"/>
  <circle cx="32" cy="32" r="5.2" fill="url(#mbe_fl_orb)"/>
  <circle cx="30.4" cy="30.3" r="1.6" fill="#f4ffdb"/>
"##,
    )
}

// ============================================================================
// ADD-ON SYSTEM & EDGE RESIZE CURSORS (11 per theme = 44 unique SVGs)
// ============================================================================

// --- SET 1 ADD-ONS: MECHANICUS-WOOD-AMBER ---

/// 1.6 Mechanicus-Wood-Amber — ns-resize
/// Pistón hidráulico remachado de latón con doble flecha vertical y núcleo ámbar incandescente.
fn svg_mwa_ns_resize() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mwa_ns_brass" x1="0" y1="0" x2="1" y2="0.4">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="50%" stop-color="#b58338"/>
      <stop offset="100%" stop-color="#5c3b15"/>
    </linearGradient>
    <linearGradient id="mwa_ns_amber" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#c64600"/>
      <stop offset="48%" stop-color="#fabd2f"/>
      <stop offset="100%" stop-color="#c64600"/>
    </linearGradient>
  </defs>
  <!-- Pistón hidráulico vertical con bridas remachadas -->
  <rect x="20" y="19" width="24" height="26" rx="2" fill="url(#mwa_ns_brass)" stroke="#2b211b" stroke-width="2.6"/>
  <rect x="20" y="19" width="24" height="6" rx="1" fill="#d4a454" stroke="#2b211b" stroke-width="2.0"/>
  <rect x="20" y="39" width="24" height="6" rx="1" fill="#9c6f2c" stroke="#2b211b" stroke-width="2.0"/>
  <circle cx="24" cy="22" r="1.2" fill="#fbf1c7"/>
  <circle cx="40" cy="22" r="1.2" fill="#69461a"/>
  <circle cx="24" cy="42" r="1.2" fill="#e8c77b"/>
  <circle cx="40" cy="42" r="1.2" fill="#4f3312"/>
  <!-- Núcleo ámbar incandescente central -->
  <rect x="26.5" y="25" width="11" height="14" rx="1.2" fill="#2b211b"/>
  <rect x="28" y="26" width="8" height="12" rx="1" fill="url(#mwa_ns_amber)"/>
  <line x1="32" y1="27" x2="32" y2="37" stroke="#fffbe0" stroke-width="1.6" stroke-linecap="round"/>
  <!-- Flecha superior -->
  <polygon points="32,4 45.5,19 36.5,19 36.5,24 27.5,24 27.5,19 18.5,19"
           fill="url(#mwa_ns_brass)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
  <polygon points="32,9.5 39,17.2 25,17.2" fill="#fabd2f"/>
  <polygon points="32,12 35.5,16.2 28.5,16.2" fill="#fffbe0"/>
  <!-- Flecha inferior -->
  <polygon points="32,60 45.5,45 36.5,45 36.5,40 27.5,40 27.5,45 18.5,45"
           fill="url(#mwa_ns_brass)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
  <polygon points="32,54.5 39,46.8 25,46.8" fill="#c64600"/>
  <polygon points="32,52 35.5,47.8 28.5,47.8" fill="#fabd2f"/>
  <line x1="21.5" y1="17.8" x2="31.5" y2="7" stroke="#fbf1c7" stroke-width="1.2" stroke-linecap="round"/>
"##,
    )
}

/// 1.7 Mechanicus-Wood-Amber — ew-resize
/// Micrómetro/riel deslizante horizontal de latón con marcas de calibración y flechas ámbar.
fn svg_mwa_ew_resize() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mwa_ew_brass" x1="0" y1="0" x2="0.4" y2="1">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="50%" stop-color="#b58338"/>
      <stop offset="100%" stop-color="#5c3b15"/>
    </linearGradient>
    <linearGradient id="mwa_ew_arrow" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#fff8d6"/>
      <stop offset="45%" stop-color="#fabd2f"/>
      <stop offset="100%" stop-color="#c64600"/>
    </linearGradient>
  </defs>
  <!-- Riel deslizante horizontal de latón -->
  <rect x="17" y="22.5" width="30" height="19" rx="2" fill="url(#mwa_ew_brass)" stroke="#2b211b" stroke-width="2.6"/>
  <rect x="17" y="26.5" width="30" height="11" fill="#4f3618" stroke="#2b211b" stroke-width="1.4"/>
  <!-- Marcas de calibración del micrómetro -->
  <g stroke="#ebdbb2" stroke-width="1.2" stroke-linecap="round">
    <line x1="22" y1="27.5" x2="22" y2="33"/>
    <line x1="25.5" y1="27.5" x2="25.5" y2="31"/>
    <line x1="29" y1="27.5" x2="29" y2="33"/>
    <line x1="32" y1="27.5" x2="32" y2="36"/>
    <line x1="35" y1="27.5" x2="35" y2="33"/>
    <line x1="38.5" y1="27.5" x2="38.5" y2="31"/>
    <line x1="42" y1="27.5" x2="42" y2="33"/>
  </g>
  <circle cx="20.5" cy="24.5" r="1.1" fill="#fbf1c7"/>
  <circle cx="43.5" cy="24.5" r="1.1" fill="#fbf1c7"/>
  <circle cx="20.5" cy="39.5" r="1.1" fill="#8f6024"/>
  <circle cx="43.5" cy="39.5" r="1.1" fill="#8f6024"/>
  <!-- Flecha izquierda ámbar -->
  <polygon points="4,32 19,19 19,27 23,27 23,37 19,37 19,45"
           fill="url(#mwa_ew_brass)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
  <polygon points="9.2,32 17.5,24.8 17.5,39.2" fill="url(#mwa_ew_arrow)"/>
  <polygon points="12.2,32 16.5,28.5 16.5,35.5" fill="#fffbe0"/>
  <!-- Flecha derecha ámbar -->
  <polygon points="60,32 45,19 45,27 41,27 41,37 45,37 45,45"
           fill="url(#mwa_ew_brass)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
  <polygon points="54.8,32 46.5,24.8 46.5,39.2" fill="url(#mwa_ew_arrow)"/>
  <polygon points="51.8,32 47.5,28.5 47.5,35.5" fill="#fffbe0"/>
"##,
    )
}

fn svg_mwa_diag_resize(id_prefix: &str, mirror_x: bool) -> String {
    let tf = if mirror_x {
        r#" transform="translate(64,0) scale(-1,1)""#
    } else {
        ""
    };
    svg_wrap(&format!(
        r##"  <defs>
    <linearGradient id="{id_prefix}_brass" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="50%" stop-color="#b58338"/>
      <stop offset="100%" stop-color="#5c3b15"/>
    </linearGradient>
    <radialGradient id="{id_prefix}_piv" cx="45%" cy="42%" r="55%">
      <stop offset="0%" stop-color="#fffbe0"/>
      <stop offset="38%" stop-color="#fabd2f"/>
      <stop offset="78%" stop-color="#c64600"/>
      <stop offset="100%" stop-color="#691c00"/>
    </radialGradient>
  </defs>
  <g{tf}>
    <!-- Anillo astrolabio central -->
    <circle cx="32" cy="32" r="14.5" fill="none" stroke="#2b211b" stroke-width="6.2"/>
    <circle cx="32" cy="32" r="14.5" fill="none" stroke="url(#{id_prefix}_brass)" stroke-width="3.2"/>
    <path d="M 22 42 A 14.5 14.5 0 0 1 42 22" fill="none" stroke="#fbf1c7" stroke-width="1.1" stroke-linecap="round"/>
    <!-- Aguja secundaria cruzada (finísima de astrolabio) -->
    <g stroke="#2b211b" stroke-width="2.0" stroke-linejoin="round">
      <polygon points="48,16 34.5,33.5 30.5,29.5" fill="#d4a454"/>
      <polygon points="16,48 29.5,30.5 33.5,34.5" fill="#8f6024"/>
    </g>
    <!-- Aguja principal diagonal NW-SE -->
    <polygon points="7,7 24,13 18.8,18.2 45.8,45.2 51,40 57,57 40,51 45.2,45.8 18.2,18.8 13,24"
             fill="url(#{id_prefix}_brass)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
    <line x1="9.5" y1="9.5" x2="22" y2="14.2" stroke="#fbf1c7" stroke-width="1.3" stroke-linecap="round"/>
    <line x1="11.5" y1="11.5" x2="52.5" y2="52.5" stroke="#fabd2f" stroke-width="1.4" stroke-linecap="round"/>
    <!-- Pivote central ámbar incandescente -->
    <circle cx="32" cy="32" r="8.2" fill="url(#{id_prefix}_brass)" stroke="#2b211b" stroke-width="2.2"/>
    <circle cx="32" cy="32" r="5.5" fill="#2b211b"/>
    <circle cx="32" cy="32" r="4.4" fill="url(#{id_prefix}_piv)"/>
    <circle cx="30.7" cy="30.6" r="1.2" fill="#fffbe0"/>
  </g>
"##
    ))
}

fn svg_mwa_zoom(is_in: bool) -> String {
    let id = if is_in { "mwa_zi" } else { "mwa_zo" };
    let vbar = if is_in {
        r##"  <line x1="27" y1="18.5" x2="27" y2="33.5" stroke="#2b211b" stroke-width="6.2" stroke-linecap="round"/>
  <line x1="27" y1="18.5" x2="27" y2="33.5" stroke="#c64600" stroke-width="4.2" stroke-linecap="round"/>
  <line x1="27" y1="19.5" x2="27" y2="32.5" stroke="#fabd2f" stroke-width="2.4" stroke-linecap="round"/>
  <line x1="27" y1="21" x2="27" y2="31" stroke="#fffbe0" stroke-width="0.9" stroke-linecap="round"/>
"##
    } else {
        ""
    };
    svg_wrap(&format!(
        r##"  <defs>
    <linearGradient id="{id}_brass" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="48%" stop-color="#b58338"/>
      <stop offset="100%" stop-color="#5c3b15"/>
    </linearGradient>
    <radialGradient id="{id}_lens" cx="42%" cy="38%" r="58%">
      <stop offset="0%" stop-color="#69461a" stop-opacity="0.88"/>
      <stop offset="65%" stop-color="#382515" stop-opacity="0.94"/>
      <stop offset="100%" stop-color="#1f150c" stop-opacity="0.97"/>
    </radialGradient>
  </defs>
  <!-- Mango torneado de latón y madera -->
  <line x1="39" y1="38" x2="55.5" y2="54.5" stroke="#2b211b" stroke-width="10.2" stroke-linecap="round"/>
  <line x1="39" y1="38" x2="55.5" y2="54.5" stroke="url(#{id}_brass)" stroke-width="5.8" stroke-linecap="round"/>
  <line x1="41" y1="40" x2="53.5" y2="52.5" stroke="#5c3b15" stroke-width="2.2" stroke-dasharray="2.4 2.6"/>
  <circle cx="56" cy="55" r="4.0" fill="url(#{id}_brass)" stroke="#2b211b" stroke-width="2.0"/>
  <!-- Aro de lupa de alquimista remachado -->
  <circle cx="27" cy="26" r="19.5" fill="url(#{id}_brass)" stroke="#2b211b" stroke-width="2.8"/>
  <path d="M 13.5 39.5 A 19 19 0 0 1 39.5 13.5" fill="none" stroke="#fbf1c7" stroke-width="1.3" stroke-linecap="round"/>
  <circle cx="27" cy="26" r="14.2" fill="url(#{id}_lens)" stroke="#2b211b" stroke-width="2.0"/>
  <!-- Filamento circular de alquimista y reflejo -->
  <path d="M 17.5 22.5 A 10.5 10.5 0 0 1 31 15.8" fill="none" stroke="#fbf1c7" stroke-width="1.4" stroke-linecap="round" stroke-opacity="0.65"/>
  <!-- Símbolo +/- ámbar incandescente (triple capa) -->
{vbar}  <line x1="19.5" y1="26" x2="34.5" y2="26" stroke="#2b211b" stroke-width="6.2" stroke-linecap="round"/>
  <line x1="19.5" y1="26" x2="34.5" y2="26" stroke="#c64600" stroke-width="4.2" stroke-linecap="round"/>
  <line x1="20.5" y1="26" x2="33.5" y2="26" stroke="#fabd2f" stroke-width="2.4" stroke-linecap="round"/>
  <line x1="22" y1="26" x2="32" y2="26" stroke="#fffbe0" stroke-width="0.9" stroke-linecap="round"/>
"##
    ))
}

/// 1.12 Mechanicus-Wood-Amber — not-allowed
/// Escudo de engranaje remachado con una X incandescente ámbar.
fn svg_mwa_not_allowed() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mwa_na_brass" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="50%" stop-color="#b58338"/>
      <stop offset="100%" stop-color="#5c3b15"/>
    </linearGradient>
    <radialGradient id="mwa_na_glow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#fabd2f" stop-opacity="0.8"/>
      <stop offset="65%" stop-color="#c64600" stop-opacity="0.35"/>
      <stop offset="100%" stop-color="#c64600" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <!-- 8 dientes del escudo-engranaje -->
  <g transform="translate(32,32)" stroke="#2b211b" stroke-width="2.4" stroke-linejoin="round">
    <rect x="-4.5" y="-27" width="9" height="54" rx="1.6" fill="url(#mwa_na_brass)"/>
    <rect x="-4.5" y="-27" width="9" height="54" rx="1.6" fill="url(#mwa_na_brass)" transform="rotate(45)"/>
    <rect x="-4.5" y="-27" width="9" height="54" rx="1.6" fill="url(#mwa_na_brass)" transform="rotate(90)"/>
    <rect x="-4.5" y="-27" width="9" height="54" rx="1.6" fill="url(#mwa_na_brass)" transform="rotate(135)"/>
  </g>
  <circle cx="32" cy="32" r="21.2" fill="url(#mwa_na_brass)" stroke="#2b211b" stroke-width="2.8"/>
  <path d="M 17 47 A 21 21 0 0 1 47 17" fill="none" stroke="#fbf1c7" stroke-width="1.3" stroke-linecap="round"/>
  <circle cx="32" cy="32" r="15.4" fill="#2b211b" stroke="#613f16" stroke-width="1.6"/>
  <circle cx="32" cy="32" r="14" fill="url(#mwa_na_glow)"/>
  <!-- Remaches -->
  <g stroke="#2b211b" stroke-width="0.9">
    <circle cx="32" cy="13.8" r="1.5" fill="#fbf1c7"/>
    <circle cx="50.2" cy="32" r="1.5" fill="#d4a454"/>
    <circle cx="32" cy="50.2" r="1.5" fill="#8f6024"/>
    <circle cx="13.8" cy="32" r="1.5" fill="#e8c77b"/>
  </g>
  <!-- X incandescente ámbar de triple capa -->
  <g stroke-linecap="round">
    <line x1="21.5" y1="21.5" x2="42.5" y2="42.5" stroke="#2b211b" stroke-width="9.5"/>
    <line x1="42.5" y1="21.5" x2="21.5" y2="42.5" stroke="#2b211b" stroke-width="9.5"/>
    <line x1="21.5" y1="21.5" x2="42.5" y2="42.5" stroke="#c64600" stroke-width="6.4"/>
    <line x1="42.5" y1="21.5" x2="21.5" y2="42.5" stroke="#c64600" stroke-width="6.4"/>
    <line x1="22.5" y1="22.5" x2="41.5" y2="41.5" stroke="#fabd2f" stroke-width="3.6"/>
    <line x1="41.5" y1="22.5" x2="22.5" y2="41.5" stroke="#fabd2f" stroke-width="3.6"/>
    <line x1="24" y1="24" x2="40" y2="40" stroke="#fffbe0" stroke-width="1.3"/>
    <line x1="40" y1="24" x2="24" y2="40" stroke="#fffbe0" stroke-width="1.3"/>
  </g>
"##,
    )
}

fn svg_mwa_side(id_prefix: &str, rot_deg: u16) -> String {
    // Base orientation: bottom_side (piston pointing down toward bolted amber bar)
    svg_wrap(&format!(
        r##"  <defs>
    <linearGradient id="{id_prefix}_brass" x1="0" y1="0" x2="1" y2="0.4">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="50%" stop-color="#b58338"/>
      <stop offset="100%" stop-color="#5c3b15"/>
    </linearGradient>
    <linearGradient id="{id_prefix}_amber" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#c64600"/>
      <stop offset="50%" stop-color="#fabd2f"/>
      <stop offset="100%" stop-color="#c64600"/>
    </linearGradient>
  </defs>
  <g transform="rotate({rot_deg} 32 32)">
    <!-- Pistón superior remachado apuntando hacia abajo -->
    <rect x="21" y="6" width="22" height="7" rx="1.5" fill="url(#{id_prefix}_brass)" stroke="#2b211b" stroke-width="2.4"/>
    <circle cx="25" cy="9.5" r="1.2" fill="#fbf1c7"/>
    <circle cx="39" cy="9.5" r="1.2" fill="#69461a"/>
    <rect x="24" y="13" width="16" height="17" fill="#5c3b15" stroke="#2b211b" stroke-width="2.2"/>
    <rect x="28" y="14" width="8" height="15" fill="url(#{id_prefix}_amber)"/>
    <line x1="32" y1="15" x2="32" y2="28" stroke="#fffbe0" stroke-width="1.4" stroke-linecap="round"/>
    <!-- Abrazaderas laterales del pistón -->
    <rect x="21.5" y="18" width="21" height="4" rx="1" fill="url(#{id_prefix}_brass)" stroke="#2b211b" stroke-width="1.6"/>
    <!-- Punta de flecha hacia la placa -->
    <polygon points="32,45 45,29 36.5,29 36.5,26 27.5,26 27.5,29 19,29"
             fill="url(#{id_prefix}_brass)" stroke="#2b211b" stroke-width="2.5" stroke-linejoin="round"/>
    <polygon points="32,40 38.5,31.2 25.5,31.2" fill="#fabd2f"/>
    <polygon points="32,37.8 35.5,32.4 28.5,32.4" fill="#fffbe0"/>
    <!-- Placa/tope atornillada inferior con franja ámbar luminosa -->
    <rect x="9" y="48" width="46" height="10" rx="2" fill="url(#{id_prefix}_brass)" stroke="#2b211b" stroke-width="2.6"/>
    <rect x="12" y="46.2" width="40" height="3.2" rx="1" fill="#fabd2f" stroke="#2b211b" stroke-width="1.2"/>
    <line x1="15" y1="47.8" x2="49" y2="47.8" stroke="#fffbe0" stroke-width="1.0" stroke-linecap="round"/>
    <g stroke="#2b211b" stroke-width="0.9">
      <circle cx="14.5" cy="53.5" r="1.8" fill="#fbf1c7"/>
      <circle cx="24" cy="53.5" r="1.5" fill="#d4a454"/>
      <circle cx="40" cy="53.5" r="1.5" fill="#b58338"/>
      <circle cx="49.5" cy="53.5" r="1.8" fill="#8f6024"/>
    </g>
  </g>
"##
    ))
}

// --- SET 2 ADD-ONS: DARKLORD-WOOD-AMBER ---

/// 2.6 DarkLord-Wood-Amber — ns-resize
/// Alabarda/lanzas góticas enfrentadas en dos tonos de acero/bronce con resplandor de brasa.
fn svg_dwa_ns_resize() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dwa_ns_lit" x1="0" y1="0" x2="1" y2="0.4">
      <stop offset="0%" stop-color="#fbf1c7"/>
      <stop offset="55%" stop-color="#c9a876"/>
      <stop offset="100%" stop-color="#5e4326"/>
    </linearGradient>
    <radialGradient id="dwa_ns_core" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#fffbe0"/>
      <stop offset="38%" stop-color="#fabd2f"/>
      <stop offset="78%" stop-color="#c64600"/>
      <stop offset="100%" stop-color="#5e1600"/>
    </radialGradient>
  </defs>
  <!-- Asta central con púas laterales -->
  <path d="M 27 16 L 37 16 L 35.5 32 L 37 48 L 27 48 L 28.5 32 Z"
        fill="#6b4e2e" stroke="#2b211b" stroke-width="2.4" stroke-linejoin="round"/>
  <!-- Hoja superior de alabarda curva -->
  <path d="M 32 4 L 44 18 L 36 22 C 42 26 42 30 35 31 L 29 31 C 22 30 22 26 28 22 L 20 18 Z"
        fill="url(#dwa_ns_lit)" stroke="#2b211b" stroke-width="2.5" stroke-linejoin="round"/>
  <path d="M 32 4 L 44 18 L 32 22 Z" fill="#6b4e2e"/>
  <line x1="30.5" y1="7" x2="23" y2="17" stroke="#fbf1c7" stroke-width="1.3" stroke-linecap="round"/>
  <!-- Hoja inferior de alabarda -->
  <path d="M 32 60 L 44 46 L 36 42 C 42 38 42 34 35 33 L 29 33 C 22 34 22 38 28 42 L 20 46 Z"
        fill="url(#dwa_ns_lit)" stroke="#2b211b" stroke-width="2.5" stroke-linejoin="round"/>
  <path d="M 32 60 L 44 46 L 32 42 Z" fill="#543c23"/>
  <line x1="30.5" y1="57" x2="23" y2="47" stroke="#ebdbb2" stroke-width="1.2" stroke-linecap="round"/>
  <!-- Núcleo de brasa ardiente en el centro -->
  <polygon points="32,24 40,32 32,40 24,32" fill="#2b211b"/>
  <polygon points="32,26 38,32 32,38 26,32" fill="#c64600"/>
  <circle cx="32" cy="32" r="4.2" fill="url(#dwa_ns_core)"/>
  <circle cx="31" cy="31" r="1.2" fill="#fffbe0"/>
"##,
    )
}

/// 2.7 DarkLord-Wood-Amber — ew-resize
/// Dos espadas bastardas opuestas horizontalmente (mitad luz, mitad sombra biselada).
fn svg_dwa_ew_resize() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dwa_ew_lit" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#fbf1c7"/>
      <stop offset="50%" stop-color="#ebdbb2"/>
      <stop offset="100%" stop-color="#b59d78"/>
    </linearGradient>
    <linearGradient id="dwa_ew_gold" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="55%" stop-color="#a8742a"/>
      <stop offset="100%" stop-color="#4d3113"/>
    </linearGradient>
  </defs>
  <!-- Hoja izquierda (mitad superior luz, inferior sombra) -->
  <polygon points="4,32 23,24.5 23,39.5" fill="url(#dwa_ew_lit)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
  <polygon points="4,32 23,32 23,39.5" fill="#6b543b"/>
  <line x1="7" y1="31" x2="21.5" y2="26.2" stroke="#fbf1c7" stroke-width="1.3" stroke-linecap="round"/>
  <!-- Hoja derecha -->
  <polygon points="60,32 41,24.5 41,39.5" fill="url(#dwa_ew_lit)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
  <polygon points="60,32 41,32 41,39.5" fill="#6b543b"/>
  <line x1="57" y1="31" x2="42.5" y2="26.2" stroke="#fbf1c7" stroke-width="1.3" stroke-linecap="round"/>
  <!-- Guardas con púas y empuñadura central -->
  <rect x="21.5" y="19" width="5" height="26" rx="1.5" fill="url(#dwa_ew_gold)" stroke="#2b211b" stroke-width="2.2"/>
  <rect x="37.5" y="19" width="5" height="26" rx="1.5" fill="url(#dwa_ew_gold)" stroke="#2b211b" stroke-width="2.2"/>
  <rect x="26.5" y="28.2" width="11" height="7.6" fill="#4a3120" stroke="#2b211b" stroke-width="2.2"/>
  <!-- Gema ardiente de unión central -->
  <polygon points="32,26.5 36.5,32 32,37.5 27.5,32" fill="#c64600" stroke="#2b211b" stroke-width="1.8"/>
  <circle cx="32" cy="32" r="2.6" fill="#fabd2f"/>
  <circle cx="31.2" cy="31.2" r="1.0" fill="#fffbe0"/>
"##,
    )
}

fn svg_dwa_diag_resize(id_prefix: &str, mirror_x: bool) -> String {
    let tf = if mirror_x {
        r#" transform="translate(64,0) scale(-1,1)""#
    } else {
        ""
    };
    svg_wrap(&format!(
        r##"  <defs>
    <linearGradient id="{id_prefix}_lit" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#fbf1c7"/>
      <stop offset="55%" stop-color="#d5b88c"/>
      <stop offset="100%" stop-color="#7c5e3a"/>
    </linearGradient>
    <radialGradient id="{id_prefix}_fire" cx="46%" cy="44%" r="55%">
      <stop offset="0%" stop-color="#fffbe0"/>
      <stop offset="38%" stop-color="#fabd2f"/>
      <stop offset="78%" stop-color="#c64600"/>
      <stop offset="100%" stop-color="#5e1600"/>
    </radialGradient>
  </defs>
  <g{tf}>
    <!-- Daga cruzada secundaria (soporte gótico) -->
    <polygon points="48,16 39,29 35,25" fill="#9c7a4e" stroke="#2b211b" stroke-width="2.2" stroke-linejoin="round"/>
    <polygon points="16,48 25,35 29,39" fill="#6b4e2e" stroke="#2b211b" stroke-width="2.2" stroke-linejoin="round"/>
    <!-- Daga bastarda principal diagonal NW-SE -->
    <polygon points="6,6 23,13 18.5,17.5 46.5,45.5 51,41 58,58 41,51 45.5,46.5 17.5,18.5 13,23"
             fill="url(#{id_prefix}_lit)" stroke="#2b211b" stroke-width="2.6" stroke-linejoin="round"/>
    <polygon points="6,6 18.5,17.5 13,23" fill="#6b4e2e"/>
    <polygon points="58,58 46.5,45.5 41,51" fill="#543c23"/>
    <line x1="8.5" y1="8.5" x2="21.5" y2="13.5" stroke="#fbf1c7" stroke-width="1.3" stroke-linecap="round"/>
    <!-- Guarda en rombo con pivote de fuego ardiente -->
    <polygon points="32,21 43,32 32,43 21,32" fill="#8f6b3e" stroke="#2b211b" stroke-width="2.4" stroke-linejoin="round"/>
    <polygon points="32,24.5 39.5,32 32,39.5 24.5,32" fill="#c64600"/>
    <circle cx="32" cy="32" r="4.6" fill="url(#{id_prefix}_fire)"/>
    <circle cx="30.8" cy="30.7" r="1.3" fill="#fffbe0"/>
  </g>
"##
    ))
}

fn svg_dwa_zoom(is_in: bool) -> String {
    let id = if is_in { "dwa_zi" } else { "dwa_zo" };
    let vbar = if is_in {
        r##"  <line x1="27" y1="19" x2="27" y2="33" stroke="#2b211b" stroke-width="6.0" stroke-linecap="round"/>
  <line x1="27" y1="19" x2="27" y2="33" stroke="#c64600" stroke-width="4.0" stroke-linecap="round"/>
  <line x1="27" y1="20" x2="27" y2="32" stroke="#fabd2f" stroke-width="2.2" stroke-linecap="round"/>
  <line x1="27" y1="21.5" x2="27" y2="30.5" stroke="#fffbe0" stroke-width="0.9" stroke-linecap="round"/>
"##
    } else {
        ""
    };
    svg_wrap(&format!(
        r##"  <defs>
    <linearGradient id="{id}_gold" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="50%" stop-color="#a8742a"/>
      <stop offset="100%" stop-color="#4d3113"/>
    </linearGradient>
    <linearGradient id="{id}_fire" x1="0.5" y1="1" x2="0.5" y2="0">
      <stop offset="0%" stop-color="#c64600"/>
      <stop offset="60%" stop-color="#fabd2f"/>
      <stop offset="100%" stop-color="#fff8d6"/>
    </linearGradient>
    <radialGradient id="{id}_lens" cx="45%" cy="40%" r="58%">
      <stop offset="0%" stop-color="#6e2e0b" stop-opacity="0.88"/>
      <stop offset="70%" stop-color="#381d0e" stop-opacity="0.95"/>
      <stop offset="100%" stop-color="#211209" stop-opacity="0.98"/>
    </radialGradient>
  </defs>
  <!-- Llamas góticas envolviendo el marco -->
  <path d="M 8 27
           C 3.5 18 7.5 10 13.5 7
           C 13 11.5 15.5 12.5 17 9.5
           C 18 4.5 22.5 1.5 27 1.5
           C 31.5 1.5 34.5 5 35.5 9
           C 38 7.5 40.5 5.5 41.5 9
           C 46.5 13 48.5 21 44.5 29
           L 40 31 L 12 31 Z"
        fill="url(#{id}_fire)" stroke="#2b211b" stroke-width="2.2" stroke-linejoin="round"/>
  <!-- Lenguas interiores brillantes de fuego -->
  <path d="M 11.5 22 C 9.5 16 12.5 11.5 15.5 10.5 C 15.5 13 18 13.5 19.5 10.5 C 21 6.5 24 4.5 27 4.5 C 30.5 4.5 32.5 7 33.5 10.5 C 36 10.5 38.5 9 39.5 12 C 42.5 15 43.5 19.5 41.5 23 Z"
        fill="#fabd2f" fill-opacity="0.85"/>
  <!-- Mango gótico ornamentado -->
  <line x1="39" y1="38" x2="55.5" y2="54.5" stroke="#2b211b" stroke-width="10" stroke-linecap="round"/>
  <line x1="39" y1="38" x2="55.5" y2="54.5" stroke="#6b3414" stroke-width="5.6" stroke-linecap="round"/>
  <line x1="41" y1="40" x2="53.5" y2="52.5" stroke="#c99b4f" stroke-width="2.4" stroke-dasharray="2.4 2.6"/>
  <polygon points="56,51.5 60.5,56 56,60.5 51.5,56" fill="url(#{id}_gold)" stroke="#2b211b" stroke-width="2.0"/>
  <!-- Aro gótico con púas y lente ardiente -->
  <circle cx="27" cy="26" r="18.2" fill="url(#{id}_gold)" stroke="#2b211b" stroke-width="2.6"/>
  <circle cx="27" cy="26" r="13.5" fill="url(#{id}_lens)" stroke="#2b211b" stroke-width="2.0"/>
  <!-- Símbolo +/- de brasa viva -->
{vbar}  <line x1="20" y1="26" x2="34" y2="26" stroke="#2b211b" stroke-width="6.0" stroke-linecap="round"/>
  <line x1="20" y1="26" x2="34" y2="26" stroke="#c64600" stroke-width="4.0" stroke-linecap="round"/>
  <line x1="21" y1="26" x2="33" y2="26" stroke="#fabd2f" stroke-width="2.2" stroke-linecap="round"/>
  <line x1="22.5" y1="26" x2="31.5" y2="26" stroke="#fffbe0" stroke-width="0.9" stroke-linecap="round"/>
"##
    ))
}

/// 2.12 DarkLord-Wood-Amber — not-allowed
/// Escudo gótico oscuro con barra diagonal de brasa ardiente.
fn svg_dwa_not_allowed() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dwa_na_rim" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2d388"/>
      <stop offset="48%" stop-color="#a8742a"/>
      <stop offset="100%" stop-color="#4d3113"/>
    </linearGradient>
    <linearGradient id="dwa_na_face" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#5c4636"/>
      <stop offset="100%" stop-color="#2b211b"/>
    </linearGradient>
  </defs>
  <!-- Escudo gótico acorazado -->
  <path d="M 32 5 L 53 12 L 52 33 C 51 46 42 54.5 32 59.5 C 22 54.5 13 46 12 33 L 11 12 Z"
        fill="url(#dwa_na_rim)" stroke="#2b211b" stroke-width="2.8" stroke-linejoin="round"/>
  <path d="M 32 10 L 48 15.5 L 47.2 32 C 46.5 42.5 39.8 49.5 32 54 C 24.2 49.5 17.5 42.5 16.8 32 L 16 15.5 Z"
        fill="url(#dwa_na_face)" stroke="#2b211b" stroke-width="1.8"/>
  <!-- Borde luminoso superior-izquierdo -->
  <polyline points="14,32 13.5,14 32,7.8" fill="none" stroke="#fbf1c7" stroke-width="1.4" stroke-linecap="round"/>
  <!-- Motivo de filigrana sutil -->
  <circle cx="32" cy="30" r="9" fill="none" stroke="#8f6b3e" stroke-width="1.2" stroke-opacity="0.65"/>
  <!-- Barra diagonal de brasa ardiente (triple capa) -->
  <line x1="16" y1="47" x2="48" y2="15" stroke="#2b211b" stroke-width="10.2" stroke-linecap="round"/>
  <line x1="16.5" y1="46.5" x2="47.5" y2="15.5" stroke="#c64600" stroke-width="6.8" stroke-linecap="round"/>
  <line x1="17.5" y1="45.5" x2="46.5" y2="16.5" stroke="#fabd2f" stroke-width="3.6" stroke-linecap="round"/>
  <line x1="19" y1="44" x2="45" y2="18" stroke="#fffbe0" stroke-width="1.3" stroke-linecap="round"/>
"##,
    )
}

fn svg_dwa_side(id_prefix: &str, rot_deg: u16) -> String {
    svg_wrap(&format!(
        r##"  <defs>
    <linearGradient id="{id_prefix}_lit" x1="0" y1="0" x2="1" y2="0.4">
      <stop offset="0%" stop-color="#fbf1c7"/>
      <stop offset="50%" stop-color="#c9a876"/>
      <stop offset="100%" stop-color="#5e4326"/>
    </linearGradient>
    <linearGradient id="{id_prefix}_fire" x1="0" y1="1" x2="0" y2="0">
      <stop offset="0%" stop-color="#c64600"/>
      <stop offset="60%" stop-color="#fabd2f"/>
      <stop offset="100%" stop-color="#fffbe0"/>
    </linearGradient>
  </defs>
  <g transform="rotate({rot_deg} 32 32)">
    <!-- Asta y empuñadura -->
    <rect x="28.5" y="6" width="7" height="22" rx="1.5" fill="#6b4e2e" stroke="#2b211b" stroke-width="2.2"/>
    <circle cx="32" cy="8.5" r="3.4" fill="url(#{id_prefix}_lit)" stroke="#2b211b" stroke-width="1.8"/>
    <!-- Hoja de alabarda/lanza gótica apuntando abajo -->
    <path d="M 32 45 L 43 28 L 36.5 23 L 43.5 16 L 35 16 L 32 19 L 29 16 L 20.5 16 L 27.5 23 L 21 28 Z"
          fill="url(#{id_prefix}_lit)" stroke="#2b211b" stroke-width="2.5" stroke-linejoin="round"/>
    <path d="M 32 45 L 43 28 L 32 23 Z" fill="#5e4326"/>
    <line x1="30.5" y1="41" x2="23" y2="28.5" stroke="#fbf1c7" stroke-width="1.2" stroke-linecap="round"/>
    <polygon points="32,37 35,28.5 32,26.5 29,28.5" fill="#fabd2f"/>
    <!-- Lenguas de fuego sobre la barrera -->
    <path d="M 14 48 L 19 41 L 24 47 L 32 40 L 40 47 L 45 41 L 50 48 Z"
          fill="url(#{id_prefix}_fire)" stroke="#2b211b" stroke-width="1.4" stroke-linejoin="round"/>
    <!-- Barrera de bronce con púas -->
    <rect x="9" y="48" width="46" height="9.5" rx="1.8" fill="url(#{id_prefix}_lit)" stroke="#2b211b" stroke-width="2.6"/>
    <line x1="11.5" y1="50" x2="52.5" y2="50" stroke="#fabd2f" stroke-width="1.5" stroke-linecap="round"/>
    <g stroke="#2b211b" stroke-width="1.6" stroke-linejoin="round">
      <polygon points="15,48 18,42.5 21,48" fill="#ebdbb2"/>
      <polygon points="43,48 46,42.5 49,48" fill="#c9a876"/>
    </g>
    <circle cx="15" cy="53.5" r="1.4" fill="#2b211b"/>
    <circle cx="32" cy="53.5" r="1.6" fill="#fabd2f" stroke="#2b211b" stroke-width="0.9"/>
    <circle cx="49" cy="53.5" r="1.4" fill="#2b211b"/>
  </g>
"##
    ))
}

// --- SET 3 ADD-ONS: DARKLORD-IRON-CRIMSON ---

/// 3.6 DarkLord-Iron-Crimson — ns-resize
/// Mordazas de calibre de hierro con púas y resorte carmesí tensado.
fn svg_dic_ns_resize() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dic_ns_iron" x1="0" y1="0" x2="1" y2="0.4">
      <stop offset="0%" stop-color="#e3e0dc"/>
      <stop offset="50%" stop-color="#7a7673"/>
      <stop offset="100%" stop-color="#2b2726"/>
    </linearGradient>
    <linearGradient id="dic_ns_crim" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#cc241d"/>
      <stop offset="50%" stop-color="#fb4934"/>
      <stop offset="100%" stop-color="#cc241d"/>
    </linearGradient>
  </defs>
  <!-- Rieles laterales del calibre -->
  <rect x="19" y="18" width="26" height="28" rx="2" fill="#332f2e" stroke="#1a1614" stroke-width="2.6"/>
  <!-- Resorte carmesí tensado en el interior (3 espiras bien separadas) -->
  <g stroke="#1a1614" stroke-width="1.2">
    <rect x="23" y="21.2" width="18" height="4.8" rx="1.2" fill="url(#dic_ns_crim)"/>
    <rect x="23" y="29.6" width="18" height="4.8" rx="1.2" fill="url(#dic_ns_crim)"/>
    <rect x="23" y="38.0" width="18" height="4.8" rx="1.2" fill="url(#dic_ns_crim)"/>
  </g>
  <line x1="25.5" y1="23.6" x2="38.5" y2="23.6" stroke="#ffd5cf" stroke-width="1.1" stroke-linecap="round"/>
  <line x1="25.5" y1="32.0" x2="38.5" y2="32.0" stroke="#ffd5cf" stroke-width="1.1" stroke-linecap="round"/>
  <line x1="25.5" y1="40.4" x2="38.5" y2="40.4" stroke="#ffd5cf" stroke-width="1.1" stroke-linecap="round"/>
  <!-- Mordaza superior con púas -->
  <path d="M 32 4 L 44.5 17.5 L 41 21.5 L 36 19.5 L 28 19.5 L 23 21.5 L 19.5 17.5 Z"
        fill="url(#dic_ns_iron)" stroke="#1a1614" stroke-width="2.6" stroke-linejoin="round"/>
  <line x1="22" y1="16.5" x2="31.5" y2="7" stroke="#f5f2ee" stroke-width="1.3" stroke-linecap="round"/>
  <!-- Mordaza inferior con púas -->
  <path d="M 32 60 L 44.5 46.5 L 41 42.5 L 36 44.5 L 28 44.5 L 23 42.5 L 19.5 46.5 Z"
        fill="url(#dic_ns_iron)" stroke="#1a1614" stroke-width="2.6" stroke-linejoin="round"/>
  <line x1="22" y1="47.5" x2="31.5" y2="57" stroke="#dedbd7" stroke-width="1.2" stroke-linecap="round"/>
  <!-- Abrazaderas con remaches -->
  <rect x="16.5" y="17.5" width="31" height="4.2" rx="1" fill="url(#dic_ns_iron)" stroke="#1a1614" stroke-width="1.7"/>
  <rect x="16.5" y="42.3" width="31" height="4.2" rx="1" fill="url(#dic_ns_iron)" stroke="#1a1614" stroke-width="1.7"/>
  <circle cx="20" cy="19.6" r="1.1" fill="#f5f2ee"/>
  <circle cx="44" cy="19.6" r="1.1" fill="#736e6b"/>
  <circle cx="20" cy="44.4" r="1.1" fill="#f5f2ee"/>
  <circle cx="44" cy="44.4" r="1.1" fill="#736e6b"/>
"##,
    )
}

/// 3.7 DarkLord-Iron-Crimson — ew-resize
/// Hojas de hierro dentadas opuestas horizontalmente con filo carmesí.
fn svg_dic_ew_resize() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dic_ew_lit" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#f0ede9"/>
      <stop offset="50%" stop-color="#8c8884"/>
      <stop offset="100%" stop-color="#363230"/>
    </linearGradient>
    <linearGradient id="dic_ew_crim" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#fb4934"/>
      <stop offset="50%" stop-color="#cc241d"/>
      <stop offset="100%" stop-color="#fb4934"/>
    </linearGradient>
  </defs>
  <!-- Hoja dentada izquierda -->
  <path d="M 4 32 L 15 24.5 L 17.5 27.5 L 22 25.5 L 24 28 L 26 28 L 26 36 L 24 36 L 22 38.5 L 17.5 36.5 L 15 39.5 Z"
        fill="url(#dic_ew_lit)" stroke="#1a1614" stroke-width="2.5" stroke-linejoin="round"/>
  <line x1="7" y1="32" x2="23" y2="32" stroke="url(#dic_ew_crim)" stroke-width="2.4" stroke-linecap="round"/>
  <line x1="8" y1="30.2" x2="15" y2="26.2" stroke="#f5f2ee" stroke-width="1.2" stroke-linecap="round"/>
  <!-- Hoja dentada derecha -->
  <path d="M 60 32 L 49 24.5 L 46.5 27.5 L 42 25.5 L 40 28 L 38 28 L 38 36 L 40 36 L 42 38.5 L 46.5 36.5 L 49 39.5 Z"
        fill="url(#dic_ew_lit)" stroke="#1a1614" stroke-width="2.5" stroke-linejoin="round"/>
  <line x1="57" y1="32" x2="41" y2="32" stroke="url(#dic_ew_crim)" stroke-width="2.4" stroke-linecap="round"/>
  <line x1="56" y1="30.2" x2="49" y2="26.2" stroke="#f5f2ee" stroke-width="1.2" stroke-linecap="round"/>
  <!-- Unión espinosa central con núcleo carmesí -->
  <rect x="25.5" y="21.5" width="4.2" height="21" rx="1" fill="#6e6a67" stroke="#1a1614" stroke-width="2.0"/>
  <rect x="34.3" y="21.5" width="4.2" height="21" rx="1" fill="#524e4c" stroke="#1a1614" stroke-width="2.0"/>
  <circle cx="32" cy="32" r="4.8" fill="#1a1614"/>
  <circle cx="32" cy="32" r="3.4" fill="#cc241d"/>
  <circle cx="32" cy="32" r="1.9" fill="#fb4934"/>
  <circle cx="31.2" cy="31.2" r="0.8" fill="#ffd5cf"/>
"##,
    )
}

fn svg_dic_diag_resize(id_prefix: &str, mirror_x: bool) -> String {
    let tf = if mirror_x {
        r#" transform="translate(64,0) scale(-1,1)""#
    } else {
        ""
    };
    svg_wrap(&format!(
        r##"  <defs>
    <linearGradient id="{id_prefix}_iron" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f0ede9"/>
      <stop offset="50%" stop-color="#7a7673"/>
      <stop offset="100%" stop-color="#2b2726"/>
    </linearGradient>
    <radialGradient id="{id_prefix}_core" cx="46%" cy="44%" r="55%">
      <stop offset="0%" stop-color="#ffd5cf"/>
      <stop offset="35%" stop-color="#fb4934"/>
      <stop offset="76%" stop-color="#cc241d"/>
      <stop offset="100%" stop-color="#520605"/>
    </radialGradient>
  </defs>
  <g{tf}>
    <!-- Doble hoja rúnica dentada diagonal -->
    <polygon points="6,6 23,12.5 21,17.5 27,19 25.5,24.5 39.5,38.5 45,37 46.5,43 51.5,41 58,58 41,51.5 43,46.5 37,45 38.5,39.5 24.5,25.5 19,27 17.5,21 12.5,23"
             fill="url(#{id_prefix}_iron)" stroke="#1a1614" stroke-width="2.6" stroke-linejoin="round"/>
    <line x1="8.5" y1="8.5" x2="21.5" y2="13.5" stroke="#f5f2ee" stroke-width="1.3" stroke-linecap="round"/>
    <line x1="11.5" y1="11.5" x2="52.5" y2="52.5" stroke="#cc241d" stroke-width="3.2" stroke-linecap="round"/>
    <line x1="12.5" y1="12.5" x2="51.5" y2="51.5" stroke="#fb4934" stroke-width="1.5" stroke-linecap="round"/>
    <!-- Núcleo carmesí central con púas -->
    <circle cx="32" cy="32" r="8.2" fill="#524e4c" stroke="#1a1614" stroke-width="2.2"/>
    <circle cx="32" cy="32" r="5.6" fill="#1a1614"/>
    <circle cx="32" cy="32" r="4.6" fill="url(#{id_prefix}_core)"/>
    <circle cx="30.8" cy="30.7" r="1.3" fill="#ffd5cf"/>
  </g>
"##
    ))
}

fn svg_dic_zoom(is_in: bool) -> String {
    let id = if is_in { "dic_zi" } else { "dic_zo" };
    let vbar = if is_in {
        r##"  <line x1="27" y1="18.5" x2="27" y2="33.5" stroke="#1a1614" stroke-width="5.6" stroke-linecap="round"/>
  <line x1="27" y1="18.5" x2="27" y2="33.5" stroke="#cc241d" stroke-width="3.6" stroke-linecap="round"/>
  <line x1="27" y1="19.5" x2="27" y2="32.5" stroke="#fb4934" stroke-width="1.9" stroke-linecap="round"/>
  <line x1="27" y1="21" x2="27" y2="31" stroke="#ffd5cf" stroke-width="0.8" stroke-linecap="round"/>
"##
    } else {
        ""
    };
    svg_wrap(&format!(
        r##"  <defs>
    <linearGradient id="{id}_iron" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#dedbd7"/>
      <stop offset="50%" stop-color="#7a7673"/>
      <stop offset="100%" stop-color="#2b2726"/>
    </linearGradient>
    <radialGradient id="{id}_lens" cx="45%" cy="42%" r="55%">
      <stop offset="0%" stop-color="#451a19" stop-opacity="0.9"/>
      <stop offset="72%" stop-color="#241514" stop-opacity="0.95"/>
      <stop offset="100%" stop-color="#171211" stop-opacity="0.98"/>
    </radialGradient>
  </defs>
  <!-- Púas de hierro alrededor de la mira telescópica -->
  <g transform="translate(27,26)" stroke="#1a1614" stroke-width="2.0" stroke-linejoin="round">
    <polygon points="0,-22.5 3.6,-15.5 -3.6,-15.5" fill="#c7c3bf"/>
    <polygon points="0,22.5 3.6,15.5 -3.6,15.5" fill="#736e6b"/>
    <polygon points="-22.5,0 -15.5,-3.6 -15.5,3.6" fill="#c7c3bf"/>
    <polygon points="22.5,0 15.5,-3.6 15.5,3.6" fill="#736e6b"/>
  </g>
  <!-- Mango de hierro remachado -->
  <line x1="39" y1="38" x2="55.5" y2="54.5" stroke="#1a1614" stroke-width="9.8" stroke-linecap="round"/>
  <line x1="39" y1="38" x2="55.5" y2="54.5" stroke="url(#{id}_iron)" stroke-width="5.4" stroke-linecap="round"/>
  <line x1="41" y1="40" x2="53.5" y2="52.5" stroke="#cc241d" stroke-width="2.2" stroke-dasharray="2.4 2.6"/>
  <polygon points="56,51.5 60.5,56 56,60.5 51.5,56" fill="#8f8b87" stroke="#1a1614" stroke-width="2.0"/>
  <!-- Aro metálico de alto contraste y lente oscuro -->
  <circle cx="27" cy="26" r="17.5" fill="url(#{id}_iron)" stroke="#1a1614" stroke-width="2.6"/>
  <path d="M 15 38 A 17.5 17.5 0 0 1 39 14" fill="none" stroke="#f5f2ee" stroke-width="1.2" stroke-linecap="round"/>
  <circle cx="27" cy="26" r="13.2" fill="url(#{id}_lens)" stroke="#1a1614" stroke-width="2.0"/>
  <!-- Retícula láser carmesí -->
  <circle cx="27" cy="26" r="10.8" fill="none" stroke="#cc241d" stroke-width="1.2" stroke-dasharray="3 2.5"/>
{vbar}  <line x1="19.5" y1="26" x2="34.5" y2="26" stroke="#1a1614" stroke-width="5.6" stroke-linecap="round"/>
  <line x1="19.5" y1="26" x2="34.5" y2="26" stroke="#cc241d" stroke-width="3.6" stroke-linecap="round"/>
  <line x1="20.5" y1="26" x2="33.5" y2="26" stroke="#fb4934" stroke-width="1.9" stroke-linecap="round"/>
  <line x1="22" y1="26" x2="32" y2="26" stroke="#ffd5cf" stroke-width="0.8" stroke-linecap="round"/>
"##
    ))
}

/// 3.12 DarkLord-Iron-Crimson — not-allowed
/// Sello rúnico de hierro con púas y corte diagonal carmesí.
fn svg_dic_not_allowed() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="dic_na_iron" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#e3e0dc"/>
      <stop offset="50%" stop-color="#7a7673"/>
      <stop offset="100%" stop-color="#2b2726"/>
    </linearGradient>
    <radialGradient id="dic_na_glow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#fb4934" stop-opacity="0.75"/>
      <stop offset="70%" stop-color="#cc241d" stop-opacity="0.25"/>
      <stop offset="100%" stop-color="#cc241d" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <!-- 8 Púas de hierro -->
  <g transform="translate(32,32)" stroke="#1a1614" stroke-width="2.1" stroke-linejoin="round">
    <polygon points="0,-28 4.8,-17.5 -4.8,-17.5" fill="#c7c3bf"/>
    <polygon points="0,28 4.8,17.5 -4.8,17.5" fill="#635f5c"/>
    <polygon points="-28,0 -17.5,-4.8 -17.5,4.8" fill="#c7c3bf"/>
    <polygon points="28,0 17.5,-4.8 17.5,4.8" fill="#635f5c"/>
    <g transform="rotate(45)">
      <polygon points="0,-25 3.6,-17.5 -3.6,-17.5" fill="#9c9894"/>
      <polygon points="0,25 3.6,17.5 -3.6,17.5" fill="#4f4b49"/>
      <polygon points="-25,0 -17.5,-3.6 -17.5,3.6" fill="#9c9894"/>
      <polygon points="25,0 17.5,-3.6 17.5,3.6" fill="#4f4b49"/>
    </g>
  </g>
  <!-- Sello rúnico circular -->
  <circle cx="32" cy="32" r="20.2" fill="url(#dic_na_iron)" stroke="#1a1614" stroke-width="2.6"/>
  <path d="M 18 46 A 20 20 0 0 1 46 18" fill="none" stroke="#f5f2ee" stroke-width="1.3" stroke-linecap="round"/>
  <circle cx="32" cy="32" r="14.2" fill="#1a1614" stroke="#474341" stroke-width="1.6"/>
  <circle cx="32" cy="32" r="13.5" fill="url(#dic_na_glow)"/>
  <circle cx="32" cy="32" r="9.6" fill="none" stroke="#7a7673" stroke-width="1.2" stroke-dasharray="3 2.2"/>
  <!-- Corte diagonal carmesí luminoso -->
  <line x1="15.5" y1="48.5" x2="48.5" y2="15.5" stroke="#1a1614" stroke-width="10.2" stroke-linecap="round"/>
  <line x1="16" y1="48" x2="48" y2="16" stroke="#cc241d" stroke-width="6.8" stroke-linecap="round"/>
  <line x1="17" y1="47" x2="47" y2="17" stroke="#fb4934" stroke-width="3.6" stroke-linecap="round"/>
  <line x1="18.5" y1="45.5" x2="45.5" y2="18.5" stroke="#ffd5cf" stroke-width="1.3" stroke-linecap="round"/>
"##,
    )
}

fn svg_dic_side(id_prefix: &str, rot_deg: u16) -> String {
    svg_wrap(&format!(
        r##"  <defs>
    <linearGradient id="{id_prefix}_iron" x1="0" y1="0" x2="1" y2="0.4">
      <stop offset="0%" stop-color="#f0ede9"/>
      <stop offset="50%" stop-color="#7a7673"/>
      <stop offset="100%" stop-color="#2b2726"/>
    </linearGradient>
    <linearGradient id="{id_prefix}_crim" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#cc241d"/>
      <stop offset="50%" stop-color="#fb4934"/>
      <stop offset="100%" stop-color="#cc241d"/>
    </linearGradient>
  </defs>
  <g transform="rotate({rot_deg} 32 32)">
    <!-- Hoja de hierro serrada apuntando abajo -->
    <path d="M 32 45 L 40 31 L 37.5 27 L 40.5 22 L 37.5 17.5 L 39.5 12 L 36.5 6 L 27.5 6 L 24.5 12 L 26.5 17.5 L 23.5 22 L 26.5 27 L 24 31 Z"
          fill="url(#{id_prefix}_iron)" stroke="#1a1614" stroke-width="2.5" stroke-linejoin="round"/>
    <path d="M 32 45 L 40 31 L 32 6 Z" fill="#474341" fill-opacity="0.65"/>
    <line x1="32" y1="11" x2="32" y2="39" stroke="#cc241d" stroke-width="3.2" stroke-linecap="round"/>
    <line x1="32" y1="12" x2="32" y2="37" stroke="#fb4934" stroke-width="1.5" stroke-linecap="round"/>
    <line x1="32" y1="15" x2="32" y2="33" stroke="#ffd5cf" stroke-width="0.7" stroke-linecap="round"/>
    <line x1="25.5" y1="30" x2="31" y2="41" stroke="#f5f2ee" stroke-width="1.2" stroke-linecap="round"/>
    <!-- Yunque/barra inferior con púas y línea carmesí brillante -->
    <rect x="8.5" y="48.5" width="47" height="9.2" rx="1.6" fill="url(#{id_prefix}_iron)" stroke="#1a1614" stroke-width="2.6"/>
    <g stroke="#1a1614" stroke-width="1.6" stroke-linejoin="round">
      <polygon points="14,48.5 17,42.5 20,48.5" fill="#dedbd7"/>
      <polygon points="44,48.5 47,42.5 50,48.5" fill="#8f8b87"/>
    </g>
    <rect x="11.5" y="46.8" width="41" height="3.0" rx="1" fill="url(#{id_prefix}_crim)" stroke="#1a1614" stroke-width="1.1"/>
    <line x1="15" y1="48.3" x2="49" y2="48.3" stroke="#ffd5cf" stroke-width="0.9" stroke-linecap="round"/>
    <circle cx="14.5" cy="54" r="1.4" fill="#e3e0dc"/>
    <circle cx="49.5" cy="54" r="1.4" fill="#736e6b"/>
  </g>
"##
    ))
}

// --- SET 4 ADD-ONS: MECHANICUS-BRONZE-EMERALD ---

/// 4.6 Mechanicus-Bronze-Emerald — ns-resize
/// Pistón de plasma de bronce con núcleo y chevrones verticales esmeralda.
fn svg_mbe_ns_resize() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mbe_ns_bronze" x1="0" y1="0" x2="1" y2="0.4">
      <stop offset="0%" stop-color="#f2cc60"/>
      <stop offset="50%" stop-color="#d79921"/>
      <stop offset="100%" stop-color="#5e410d"/>
    </linearGradient>
    <radialGradient id="mbe_ns_plasma" cx="50%" cy="50%" r="55%">
      <stop offset="0%" stop-color="#f4ffdb"/>
      <stop offset="35%" stop-color="#b8bb26"/>
      <stop offset="72%" stop-color="#56c76e"/>
      <stop offset="100%" stop-color="#1d522e"/>
    </radialGradient>
  </defs>
  <!-- Pistón de plasma de bronce -->
  <rect x="19" y="19" width="26" height="26" rx="3" fill="url(#mbe_ns_bronze)" stroke="#1e1b16" stroke-width="2.6"/>
  <rect x="24" y="22.5" width="16" height="19" rx="2" fill="#1e1b16"/>
  <rect x="25.5" y="24" width="13" height="16" rx="1.5" fill="url(#mbe_ns_plasma)"/>
  <!-- Anillos de bobina -->
  <line x1="25" y1="29" x2="39" y2="29" stroke="#1e1b16" stroke-width="1.4"/>
  <line x1="25" y1="35" x2="39" y2="35" stroke="#1e1b16" stroke-width="1.4"/>
  <!-- Chevrón superior esmeralda -->
  <polygon points="32,4.5 46,19.5 39,19.5 32,12 25,19.5 18,19.5"
           fill="url(#mbe_ns_bronze)" stroke="#1e1b16" stroke-width="2.5" stroke-linejoin="round"/>
  <polyline points="23.5,17.5 32,8.5 40.5,17.5" fill="none" stroke="#8ec07c" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>
  <polyline points="25.5,16.8 32,10 38.5,16.8" fill="none" stroke="#f4ffdb" stroke-width="0.9" stroke-linecap="round" stroke-linejoin="round"/>
  <!-- Chevrón inferior esmeralda -->
  <polygon points="32,59.5 46,44.5 39,44.5 32,52 25,44.5 18,44.5"
           fill="url(#mbe_ns_bronze)" stroke="#1e1b16" stroke-width="2.5" stroke-linejoin="round"/>
  <polyline points="23.5,46.5 32,55.5 40.5,46.5" fill="none" stroke="#8ec07c" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>
  <polyline points="25.5,47.2 32,54 38.5,47.2" fill="none" stroke="#f4ffdb" stroke-width="0.9" stroke-linecap="round" stroke-linejoin="round"/>
"##,
    )
}

/// 4.7 Mechanicus-Bronze-Emerald — ew-resize
/// Conducto de plasma horizontal de bronce con flechas opuestas esmeralda.
fn svg_mbe_ew_resize() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mbe_ew_bronze" x1="0" y1="0" x2="0.4" y2="1">
      <stop offset="0%" stop-color="#f2cc60"/>
      <stop offset="50%" stop-color="#d79921"/>
      <stop offset="100%" stop-color="#5e410d"/>
    </linearGradient>
    <radialGradient id="mbe_ew_plasma" cx="50%" cy="50%" r="55%">
      <stop offset="0%" stop-color="#f4ffdb"/>
      <stop offset="35%" stop-color="#b8bb26"/>
      <stop offset="72%" stop-color="#56c76e"/>
      <stop offset="100%" stop-color="#1d522e"/>
    </radialGradient>
  </defs>
  <!-- Conducto horizontal de plasma -->
  <rect x="17" y="21.5" width="30" height="21" rx="2.5" fill="url(#mbe_ew_bronze)" stroke="#1e1b16" stroke-width="2.6"/>
  <rect x="20.5" y="25.5" width="23" height="13" rx="1.8" fill="#1e1b16"/>
  <rect x="22" y="27" width="20" height="10" rx="1.2" fill="url(#mbe_ew_plasma)"/>
  <!-- Anillos de contención del conducto -->
  <rect x="25.5" y="23.5" width="3" height="17" fill="#d79921" stroke="#1e1b16" stroke-width="1.2"/>
  <rect x="35.5" y="23.5" width="3" height="17" fill="#d79921" stroke="#1e1b16" stroke-width="1.2"/>
  <!-- Flecha izquierda esmeralda -->
  <polygon points="4.5,32 19,18.5 19,26.5 22,26.5 22,37.5 19,37.5 19,45.5"
           fill="url(#mbe_ew_bronze)" stroke="#1e1b16" stroke-width="2.5" stroke-linejoin="round"/>
  <polygon points="9.5,32 17.5,24.8 17.5,39.2" fill="#8ec07c"/>
  <polygon points="12.5,32 16.5,28.5 16.5,35.5" fill="#f4ffdb"/>
  <!-- Flecha derecha esmeralda -->
  <polygon points="59.5,32 45,18.5 45,26.5 42,26.5 42,37.5 45,37.5 45,45.5"
           fill="url(#mbe_ew_bronze)" stroke="#1e1b16" stroke-width="2.5" stroke-linejoin="round"/>
  <polygon points="54.5,32 46.5,24.8 46.5,39.2" fill="#8ec07c"/>
  <polygon points="51.5,32 47.5,28.5 47.5,35.5" fill="#f4ffdb"/>
"##,
    )
}

fn svg_mbe_diag_resize(id_prefix: &str, mirror_x: bool) -> String {
    let tf = if mirror_x {
        r#" transform="translate(64,0) scale(-1,1)""#
    } else {
        ""
    };
    svg_wrap(&format!(
        r##"  <defs>
    <linearGradient id="{id_prefix}_bronze" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2cc60"/>
      <stop offset="50%" stop-color="#d79921"/>
      <stop offset="100%" stop-color="#5e410d"/>
    </linearGradient>
    <radialGradient id="{id_prefix}_core" cx="44%" cy="42%" r="55%">
      <stop offset="0%" stop-color="#f4ffdb"/>
      <stop offset="35%" stop-color="#b8bb26"/>
      <stop offset="72%" stop-color="#56c76e"/>
      <stop offset="100%" stop-color="#1d522e"/>
    </radialGradient>
  </defs>
  <g{tf}>
    <!-- Flechas de circuito en diagonal NW-SE -->
    <polygon points="6.5,6.5 24,13 18.8,18.2 45.8,45.2 51,40 57.5,57.5 40,51 45.2,45.8 18.2,18.8 13,24"
             fill="url(#{id_prefix}_bronze)" stroke="#1e1b16" stroke-width="2.6" stroke-linejoin="round"/>
    <!-- Trazos luminosos de circuito esmeralda -->
    <line x1="12" y1="12" x2="52" y2="52" stroke="#1e1b16" stroke-width="4.2" stroke-linecap="round"/>
    <line x1="12.5" y1="12.5" x2="51.5" y2="51.5" stroke="#8ec07c" stroke-width="2.4" stroke-linecap="round"/>
    <line x1="14" y1="14" x2="50" y2="50" stroke="#f4ffdb" stroke-width="0.9" stroke-linecap="round"/>
    <!-- Nodo hexagonal central de plasma verde -->
    <polygon points="32,20.5 42,26.2 42,37.8 32,43.5 22,37.8 22,26.2"
             fill="url(#{id_prefix}_bronze)" stroke="#1e1b16" stroke-width="2.4" stroke-linejoin="round"/>
    <circle cx="32" cy="32" r="6.4" fill="#1e1b16"/>
    <circle cx="32" cy="32" r="5.2" fill="url(#{id_prefix}_core)"/>
    <circle cx="30.6" cy="30.5" r="1.5" fill="#f4ffdb"/>
  </g>
"##
    ))
}

fn svg_mbe_zoom(is_in: bool) -> String {
    let id = if is_in { "mbe_zi" } else { "mbe_zo" };
    let vbar = if is_in {
        r##"  <line x1="27" y1="19" x2="27" y2="33" stroke="#1e1b16" stroke-width="5.8" stroke-linecap="round"/>
  <line x1="27" y1="19" x2="27" y2="33" stroke="#427b58" stroke-width="3.8" stroke-linecap="round"/>
  <line x1="27" y1="20" x2="27" y2="32" stroke="#b8bb26" stroke-width="2.1" stroke-linecap="round"/>
  <line x1="27" y1="21.5" x2="27" y2="30.5" stroke="#f4ffdb" stroke-width="0.8" stroke-linecap="round"/>
"##
    } else {
        ""
    };
    svg_wrap(&format!(
        r##"  <defs>
    <linearGradient id="{id}_bronze" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2cc60"/>
      <stop offset="48%" stop-color="#c98e20"/>
      <stop offset="100%" stop-color="#5e410d"/>
    </linearGradient>
    <linearGradient id="{id}_blade" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#5c6b58"/>
      <stop offset="100%" stop-color="#273026"/>
    </linearGradient>
  </defs>
  <!-- Mango biónico de bronce con conducto verde -->
  <line x1="39" y1="38" x2="55.5" y2="54.5" stroke="#1e1b16" stroke-width="9.8" stroke-linecap="round"/>
  <line x1="39" y1="38" x2="55.5" y2="54.5" stroke="url(#{id}_bronze)" stroke-width="5.4" stroke-linecap="round"/>
  <line x1="41" y1="40" x2="53.5" y2="52.5" stroke="#8ec07c" stroke-width="1.8" stroke-linecap="round"/>
  <circle cx="56" cy="55" r="3.8" fill="url(#{id}_bronze)" stroke="#1e1b16" stroke-width="2.0"/>
  <!-- Ocular hexagonal de bronce -->
  <polygon points="27,5.5 45,15.8 45,36.2 27,46.5 9,36.2 9,15.8"
           fill="url(#{id}_bronze)" stroke="#1e1b16" stroke-width="2.6" stroke-linejoin="round"/>
  <circle cx="27" cy="26" r="14" fill="#1e1b16"/>
  <circle cx="27" cy="26" r="12.6" fill="none" stroke="#8ec07c" stroke-width="2.0"/>
  <!-- Láminas de diafragma mecánico -->
  <g transform="translate(27,26)" stroke="#1e1b16" stroke-width="1.2">
    <path d="M 0 -11.8 A 11.8 11.8 0 0 1 10.2 -5.9 L 4 -2 L -1.5 -5 Z" fill="url(#{id}_blade)"/>
    <path d="M 0 -11.8 A 11.8 11.8 0 0 1 10.2 -5.9 L 4 -2 L -1.5 -5 Z" fill="url(#{id}_blade)" transform="rotate(60)"/>
    <path d="M 0 -11.8 A 11.8 11.8 0 0 1 10.2 -5.9 L 4 -2 L -1.5 -5 Z" fill="url(#{id}_blade)" transform="rotate(120)"/>
    <path d="M 0 -11.8 A 11.8 11.8 0 0 1 10.2 -5.9 L 4 -2 L -1.5 -5 Z" fill="url(#{id}_blade)" transform="rotate(180)"/>
    <path d="M 0 -11.8 A 11.8 11.8 0 0 1 10.2 -5.9 L 4 -2 L -1.5 -5 Z" fill="url(#{id}_blade)" transform="rotate(240)"/>
    <path d="M 0 -11.8 A 11.8 11.8 0 0 1 10.2 -5.9 L 4 -2 L -1.5 -5 Z" fill="url(#{id}_blade)" transform="rotate(300)"/>
  </g>
  <!-- Símbolo +/- esmeralda brillante -->
{vbar}  <line x1="20" y1="26" x2="34" y2="26" stroke="#1e1b16" stroke-width="5.8" stroke-linecap="round"/>
  <line x1="20" y1="26" x2="34" y2="26" stroke="#427b58" stroke-width="3.8" stroke-linecap="round"/>
  <line x1="21" y1="26" x2="33" y2="26" stroke="#b8bb26" stroke-width="2.1" stroke-linecap="round"/>
  <line x1="22.5" y1="26" x2="31.5" y2="26" stroke="#f4ffdb" stroke-width="0.8" stroke-linecap="round"/>
"##
    ))
}

/// 4.12 Mechanicus-Bronze-Emerald — not-allowed
/// Anillo agrietado de bronce con símbolo de riesgo tachado en esmeralda.
fn svg_mbe_not_allowed() -> String {
    svg_wrap(
        r##"  <defs>
    <linearGradient id="mbe_na_bronze" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#f2cc60"/>
      <stop offset="48%" stop-color="#c98e20"/>
      <stop offset="100%" stop-color="#5e410d"/>
    </linearGradient>
    <radialGradient id="mbe_na_glow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#8ec07c" stop-opacity="0.7"/>
      <stop offset="70%" stop-color="#427b58" stop-opacity="0.25"/>
      <stop offset="100%" stop-color="#427b58" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <!-- Fondo oscuro y anillo de bronce agrietado -->
  <circle cx="32" cy="32" r="22" fill="#1e1b16" fill-opacity="0.92"/>
  <circle cx="32" cy="32" r="21" fill="none" stroke="#1e1b16" stroke-width="7.8"/>
  <circle cx="32" cy="32" r="21" fill="none" stroke="url(#mbe_na_bronze)" stroke-width="4.6"/>
  <path d="M 17 47 A 21 21 0 0 1 47 17" fill="none" stroke="#f7e3a1" stroke-width="1.2" stroke-linecap="round"/>
  <!-- Grietas mecánicas en el anillo -->
  <polyline points="21,11 23,16 19,19" fill="none" stroke="#1e1b16" stroke-width="1.6"/>
  <polyline points="45,44 41,47 43,52" fill="none" stroke="#1e1b16" stroke-width="1.6"/>
  <!-- Símbolo de riesgo biológico estilizado esmeralda -->
  <circle cx="32" cy="32" r="15" fill="url(#mbe_na_glow)"/>
  <g fill="none" stroke="#8ec07c" stroke-width="2.2">
    <circle cx="32" cy="24.8" r="5.6"/>
    <circle cx="25.8" cy="35.6" r="5.6"/>
    <circle cx="38.2" cy="35.6" r="5.6"/>
  </g>
  <circle cx="32" cy="32" r="2.8" fill="#1e1b16" stroke="#b8bb26" stroke-width="1.4"/>
  <!-- Barra diagonal de bloqueo esmeralda (triple capa) -->
  <line x1="16.5" y1="47.5" x2="47.5" y2="16.5" stroke="#1e1b16" stroke-width="9.6" stroke-linecap="round"/>
  <line x1="17" y1="47" x2="47" y2="17" stroke="#427b58" stroke-width="6.4" stroke-linecap="round"/>
  <line x1="18" y1="46" x2="46" y2="18" stroke="#b8bb26" stroke-width="3.2" stroke-linecap="round"/>
  <line x1="19.5" y1="44.5" x2="44.5" y2="19.5" stroke="#f4ffdb" stroke-width="1.2" stroke-linecap="round"/>
"##,
    )
}

fn svg_mbe_side(id_prefix: &str, rot_deg: u16) -> String {
    svg_wrap(&format!(
        r##"  <defs>
    <linearGradient id="{id_prefix}_bronze" x1="0" y1="0" x2="1" y2="0.4">
      <stop offset="0%" stop-color="#f2cc60"/>
      <stop offset="50%" stop-color="#c98e20"/>
      <stop offset="100%" stop-color="#5e410d"/>
    </linearGradient>
    <radialGradient id="{id_prefix}_plasma" cx="50%" cy="50%" r="55%">
      <stop offset="0%" stop-color="#f4ffdb"/>
      <stop offset="35%" stop-color="#b8bb26"/>
      <stop offset="72%" stop-color="#56c76e"/>
      <stop offset="100%" stop-color="#1d522e"/>
    </radialGradient>
  </defs>
  <g transform="rotate({rot_deg} 32 32)">
    <!-- Terminal superior y flecha de circuito de bronce apuntando abajo -->
    <rect x="22" y="6" width="20" height="5.5" rx="1.4" fill="url(#{id_prefix}_bronze)" stroke="#1e1b16" stroke-width="2.0"/>
    <polygon points="32,44.5 45,28.5 37,28.5 37,11.5 27,11.5 27,28.5 19,28.5"
             fill="url(#{id_prefix}_bronze)" stroke="#1e1b16" stroke-width="2.5" stroke-linejoin="round"/>
    <!-- Trazos de plasma verde dentro de la flecha -->
    <line x1="32" y1="14" x2="32" y2="33" stroke="#1e1b16" stroke-width="4.2" stroke-linecap="round"/>
    <line x1="32" y1="14.5" x2="32" y2="32.5" stroke="#8ec07c" stroke-width="2.4" stroke-linecap="round"/>
    <line x1="32" y1="16" x2="32" y2="31" stroke="#f4ffdb" stroke-width="0.9" stroke-linecap="round"/>
    <polygon points="32,39.5 38.5,31 25.5,31" fill="#b8bb26"/>
    <polygon points="32,37 35.2,32.2 28.8,32.2" fill="#f4ffdb"/>
    <!-- Barrera hexagonal de plasma verde -->
    <polygon points="10,48 54,48 57.5,53 54,58 10,58 6.5,53"
             fill="url(#{id_prefix}_bronze)" stroke="#1e1b16" stroke-width="2.5" stroke-linejoin="round"/>
    <rect x="13" y="49.8" width="38" height="6.4" rx="1.4" fill="#1e1b16"/>
    <rect x="14.5" y="51" width="35" height="4.0" rx="1" fill="url(#{id_prefix}_plasma)"/>
    <line x1="17" y1="53" x2="47" y2="53" stroke="#f4ffdb" stroke-width="1.0" stroke-linecap="round"/>
  </g>
"##
    ))
}

fn build_cursors(id: ThemeId) -> Vec<CursorDef> {
    match id {
        ThemeId::MechanicusWoodAmber => vec![
            CursorDef {
                name: "left_ptr",
                hotspot: HotspotKind::LeftPtr,
                svg: svg_mwa_left_ptr(),
            },
            CursorDef {
                name: "watch",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_watch(),
            },
            CursorDef {
                name: "hand2",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_hand2(),
            },
            CursorDef {
                name: "xterm",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_xterm(),
            },
            CursorDef {
                name: "fleur",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_fleur(),
            },
            CursorDef {
                name: "ns-resize",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_ns_resize(),
            },
            CursorDef {
                name: "ew-resize",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_ew_resize(),
            },
            CursorDef {
                name: "nwse-resize",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_diag_resize("mwa_nwse", false),
            },
            CursorDef {
                name: "nesw-resize",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_diag_resize("mwa_nesw", true),
            },
            CursorDef {
                name: "zoom-in",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_zoom(true),
            },
            CursorDef {
                name: "zoom-out",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_zoom(false),
            },
            CursorDef {
                name: "not-allowed",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_not_allowed(),
            },
            CursorDef {
                name: "bottom_side",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_side("mwa_bot", 0),
            },
            CursorDef {
                name: "top_side",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_side("mwa_top", 180),
            },
            CursorDef {
                name: "left_side",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_side("mwa_lft", 90),
            },
            CursorDef {
                name: "right_side",
                hotspot: HotspotKind::Center,
                svg: svg_mwa_side("mwa_rgt", 270),
            },
        ],
        ThemeId::DarkLordWoodAmber => vec![
            CursorDef {
                name: "left_ptr",
                hotspot: HotspotKind::LeftPtr,
                svg: svg_dwa_left_ptr(),
            },
            CursorDef {
                name: "watch",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_watch(),
            },
            CursorDef {
                name: "hand2",
                hotspot: HotspotKind::SwordTip,
                svg: svg_dwa_hand2(),
            },
            CursorDef {
                name: "xterm",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_xterm(),
            },
            CursorDef {
                name: "fleur",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_fleur(),
            },
            CursorDef {
                name: "ns-resize",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_ns_resize(),
            },
            CursorDef {
                name: "ew-resize",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_ew_resize(),
            },
            CursorDef {
                name: "nwse-resize",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_diag_resize("dwa_nwse", false),
            },
            CursorDef {
                name: "nesw-resize",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_diag_resize("dwa_nesw", true),
            },
            CursorDef {
                name: "zoom-in",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_zoom(true),
            },
            CursorDef {
                name: "zoom-out",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_zoom(false),
            },
            CursorDef {
                name: "not-allowed",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_not_allowed(),
            },
            CursorDef {
                name: "bottom_side",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_side("dwa_bot", 0),
            },
            CursorDef {
                name: "top_side",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_side("dwa_top", 180),
            },
            CursorDef {
                name: "left_side",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_side("dwa_lft", 90),
            },
            CursorDef {
                name: "right_side",
                hotspot: HotspotKind::Center,
                svg: svg_dwa_side("dwa_rgt", 270),
            },
        ],
        ThemeId::DarkLordIronCrimson => vec![
            CursorDef {
                name: "left_ptr",
                hotspot: HotspotKind::LeftPtr,
                svg: svg_dic_left_ptr(),
            },
            CursorDef {
                name: "watch",
                hotspot: HotspotKind::Center,
                svg: svg_dic_watch(),
            },
            CursorDef {
                name: "hand2",
                hotspot: HotspotKind::SwordTip,
                svg: svg_dic_hand2(),
            },
            CursorDef {
                name: "xterm",
                hotspot: HotspotKind::Center,
                svg: svg_dic_xterm(),
            },
            CursorDef {
                name: "fleur",
                hotspot: HotspotKind::Center,
                svg: svg_dic_fleur(),
            },
            CursorDef {
                name: "ns-resize",
                hotspot: HotspotKind::Center,
                svg: svg_dic_ns_resize(),
            },
            CursorDef {
                name: "ew-resize",
                hotspot: HotspotKind::Center,
                svg: svg_dic_ew_resize(),
            },
            CursorDef {
                name: "nwse-resize",
                hotspot: HotspotKind::Center,
                svg: svg_dic_diag_resize("dic_nwse", false),
            },
            CursorDef {
                name: "nesw-resize",
                hotspot: HotspotKind::Center,
                svg: svg_dic_diag_resize("dic_nesw", true),
            },
            CursorDef {
                name: "zoom-in",
                hotspot: HotspotKind::Center,
                svg: svg_dic_zoom(true),
            },
            CursorDef {
                name: "zoom-out",
                hotspot: HotspotKind::Center,
                svg: svg_dic_zoom(false),
            },
            CursorDef {
                name: "not-allowed",
                hotspot: HotspotKind::Center,
                svg: svg_dic_not_allowed(),
            },
            CursorDef {
                name: "bottom_side",
                hotspot: HotspotKind::Center,
                svg: svg_dic_side("dic_bot", 0),
            },
            CursorDef {
                name: "top_side",
                hotspot: HotspotKind::Center,
                svg: svg_dic_side("dic_top", 180),
            },
            CursorDef {
                name: "left_side",
                hotspot: HotspotKind::Center,
                svg: svg_dic_side("dic_lft", 90),
            },
            CursorDef {
                name: "right_side",
                hotspot: HotspotKind::Center,
                svg: svg_dic_side("dic_rgt", 270),
            },
        ],
        ThemeId::MechanicusBronzeEmerald => vec![
            CursorDef {
                name: "left_ptr",
                hotspot: HotspotKind::LeftPtr,
                svg: svg_mbe_left_ptr(),
            },
            CursorDef {
                name: "watch",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_watch(),
            },
            CursorDef {
                name: "hand2",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_hand2(),
            },
            CursorDef {
                name: "xterm",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_xterm(),
            },
            CursorDef {
                name: "fleur",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_fleur(),
            },
            CursorDef {
                name: "ns-resize",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_ns_resize(),
            },
            CursorDef {
                name: "ew-resize",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_ew_resize(),
            },
            CursorDef {
                name: "nwse-resize",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_diag_resize("mbe_nwse", false),
            },
            CursorDef {
                name: "nesw-resize",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_diag_resize("mbe_nesw", true),
            },
            CursorDef {
                name: "zoom-in",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_zoom(true),
            },
            CursorDef {
                name: "zoom-out",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_zoom(false),
            },
            CursorDef {
                name: "not-allowed",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_not_allowed(),
            },
            CursorDef {
                name: "bottom_side",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_side("mbe_bot", 0),
            },
            CursorDef {
                name: "top_side",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_side("mbe_top", 180),
            },
            CursorDef {
                name: "left_side",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_side("mbe_lft", 90),
            },
            CursorDef {
                name: "right_side",
                hotspot: HotspotKind::Center,
                svg: svg_mbe_side("mbe_rgt", 270),
            },
        ],
    }
}

fn path_str(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("Non-UTF-8 path: {}", path.display()))
}

fn run_cmd(program: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| format!("Failed to execute `{program}`: {e}"))?;
    if !status.success() {
        return Err(format!(
            "Command `{program} {}` exited with {status}",
            args.join(" ")
        ));
    }
    Ok(())
}

/// Crea o reemplaza un symlink de forma segura / Force-creates or replaces a symlink.
fn create_symlink_force(target: &str, link_path: &Path) -> Result<(), String> {
    if link_path.exists() || link_path.symlink_metadata().is_ok() {
        fs::remove_file(link_path)
            .map_err(|e| format!("Failed to remove existing {}: {e}", link_path.display()))?;
    }
    symlink(target, link_path).map_err(|e| {
        format!(
            "Failed to create symlink {} -> {}: {e}",
            link_path.display(),
            target
        )
    })
}

/// Compila un tema completo: SVG -> PNG (8 tamaños) -> Xcursor + symlinks.
/// Builds a full theme: SVG -> PNG (8 sizes) -> Xcursor binaries + symlinks.
fn generate_theme(theme: &ThemeSpec, build_root: &Path, icons_root: &Path) -> Result<(), String> {
    let theme_build = build_root.join(theme.name);
    let svg_dir = theme_build.join("svg");
    let png_dir = theme_build.join("png");
    let cfg_dir = theme_build.join("cfg");

    if theme_build.exists() {
        fs::remove_dir_all(&theme_build).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&svg_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&png_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&cfg_dir).map_err(|e| e.to_string())?;

    let install_dir = icons_root.join(theme.name);
    let cursors_dir = install_dir.join("cursors");
    if cursors_dir.exists() {
        fs::remove_dir_all(&cursors_dir).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&cursors_dir).map_err(|e| e.to_string())?;

    let sizes: [u32; 8] = [20, 24, 28, 32, 36, 40, 44, 48];
    let cursors = build_cursors(theme.id);

    for cursor in &cursors {
        let svg_path = svg_dir.join(format!("{}.svg", cursor.name));
        fs::write(&svg_path, &cursor.svg)
            .map_err(|e| format!("Failed to write {}: {e}", svg_path.display()))?;

        let mut cfg_lines = String::new();
        for size in sizes {
            let png_path = png_dir.join(format!("{}_{}.png", cursor.name, size));
            let size_str = size.to_string();
            run_cmd(
                "rsvg-convert",
                &[
                    "-w",
                    &size_str,
                    "-h",
                    &size_str,
                    path_str(&svg_path)?,
                    "-o",
                    path_str(&png_path)?,
                ],
            )?;
            let (hx, hy) = cursor.hotspot.coords(size);
            cfg_lines.push_str(&format!("{size} {hx} {hy} {}\n", png_path.display()));
        }

        let cfg_path = cfg_dir.join(format!("{}.cursor", cursor.name));
        fs::write(&cfg_path, cfg_lines)
            .map_err(|e| format!("Failed to write {}: {e}", cfg_path.display()))?;

        let out_cursor = cursors_dir.join(cursor.name);
        run_cmd(
            "xcursorgen",
            &[path_str(&cfg_path)?, path_str(&out_cursor)?],
        )?;
    }

    // Write valid index.theme
    let index_content = format!(
        "[Icon Theme]\nName={}\nComment={}\nInherits=Adwaita\n",
        theme.name, theme.comment
    );
    fs::write(install_dir.join("index.theme"), index_content)
        .map_err(|e| format!("Failed to write index.theme: {e}"))?;

    // Standard X11/GTK symlinks (avoids Adwaita fallback on drag/move/link/busy)
    let symlinks: &[(&str, &str)] = &[
        // left_ptr aliases
        ("default", "left_ptr"),
        ("arrow", "left_ptr"),
        ("top_left_arrow", "left_ptr"),
        ("left_ptr_watch", "left_ptr"),
        ("alias", "left_ptr"),
        // watch aliases
        ("wait", "watch"),
        ("progress", "watch"),
        ("busy", "watch"),
        ("00000000000000020000000000000000", "watch"),
        // hand2 aliases
        ("pointer", "hand2"),
        ("hand1", "hand2"),
        ("link", "hand2"),
        ("pointing_hand", "hand2"),
        ("e29285e634086352946a0e7090d3b822", "hand2"),
        // xterm aliases
        ("text", "xterm"),
        ("ibeam", "xterm"),
        ("i-beam", "xterm"),
        // fleur aliases (window/tab drag, grab, dnd)
        ("move", "fleur"),
        ("size_all", "fleur"),
        ("all-scroll", "fleur"),
        ("grab", "fleur"),
        ("grabbing", "fleur"),
        ("closedhand", "fleur"),
        ("openhand", "fleur"),
        ("dnd-move", "fleur"),
        ("dnd-copy", "fleur"),
        ("dnd-none", "fleur"),
        ("4498f0e0c1937ffe01fd06f973665830", "fleur"),
        // ns-resize aliases
        ("sb_v_double_arrow", "ns-resize"),
        ("v_double_arrow", "ns-resize"),
        ("row-resize", "ns-resize"),
        ("size_ver", "ns-resize"),
        // ew-resize aliases
        ("sb_h_double_arrow", "ew-resize"),
        ("h_double_arrow", "ew-resize"),
        ("col-resize", "ew-resize"),
        ("size_hor", "ew-resize"),
        // nwse-resize aliases
        ("size_fdiag", "nwse-resize"),
        ("top_left_corner", "nwse-resize"),
        ("bottom_right_corner", "nwse-resize"),
        ("nw-resize", "nwse-resize"),
        ("se-resize", "nwse-resize"),
        // nesw-resize aliases
        ("size_bdiag", "nesw-resize"),
        ("top_right_corner", "nesw-resize"),
        ("bottom_left_corner", "nesw-resize"),
        ("ne-resize", "nesw-resize"),
        ("sw-resize", "nesw-resize"),
        // edge resize aliases
        ("s-resize", "bottom_side"),
        ("n-resize", "top_side"),
        ("w-resize", "left_side"),
        ("e-resize", "right_side"),
        // not-allowed aliases
        ("no-drop", "not-allowed"),
        ("crossed_circle", "not-allowed"),
        ("forbidden", "not-allowed"),
        ("circle", "not-allowed"),
    ];

    for (alias, target) in symlinks {
        create_symlink_force(target, &cursors_dir.join(alias))?;
    }

    println!(
        "[OK] Tema '{}' compilado en 8 tamaños (20..48) con {} symlinks e instalado en {}",
        theme.name,
        symlinks.len(),
        install_dir.display()
    );
    Ok(())
}

/// Punto de entrada: compila los 4 temas en `~/cursor-gen-gruvbox/build` y los instala en `~/.local/share/icons`.
/// Entry point: builds all 4 themes under `~/cursor-gen-gruvbox/build` and installs them to `~/.local/share/icons`.
fn main() {
    let home = env::var("HOME").expect("HOME environment variable not set");
    let project_dir = PathBuf::from(&home).join("cursor-gen-gruvbox");
    let build_root = project_dir.join("build");
    let icons_root = PathBuf::from(&home).join(".local/share/icons");

    let themes = [
        ThemeSpec {
            id: ThemeId::MechanicusWoodAmber,
            name: "Mechanicus-Wood-Amber",
            comment: "Adeptus Mechanicus Industrial Wood & Amber Cursor Set",
        },
        ThemeSpec {
            id: ThemeId::DarkLordWoodAmber,
            name: "DarkLord-Wood-Amber",
            comment: "Dark Lord Gothic Wood & Blazing Amber Cursor Set",
        },
        ThemeSpec {
            id: ThemeId::DarkLordIronCrimson,
            name: "DarkLord-Iron-Crimson",
            comment: "Dark Lord Grimdark Iron & Crimson Cursor Set",
        },
        ThemeSpec {
            id: ThemeId::MechanicusBronzeEmerald,
            name: "Mechanicus-Bronze-Emerald",
            comment: "Adeptus Mechanicus Relic Bronze & Emerald Plasma Cursor Set",
        },
    ];

    for theme in &themes {
        if let Err(err) = generate_theme(theme, &build_root, &icons_root) {
            eprintln!("[ERROR] {}: {err}", theme.name);
            std::process::exit(1);
        }
    }

    println!("Todos los 4 sets de cursores (20, 24, 28, 32, 36, 40, 44, 48) compilados e instalados.");
}
