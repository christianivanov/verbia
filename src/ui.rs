use crate::idioma::Textos;
use crate::lexico::Lexico;
use crate::vida::Mundo;
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Padding, Paragraph},
    Frame,
};
use std::time::Instant;

pub const ANCHO_CELDA: usize = 10;
pub const ANCHO_PANEL: u16 = 46;
const ALTO_VERSO: u16 = 6;
/// Filas que la galería deja libres: una arriba y tres abajo, para la frase y la firma.
const MARGEN_GALERIA: u16 = 4;

type Rgb = (f32, f32, f32);

// ── Temas ───────────────────────────────────────────────────────────────────

/// Todo lo que cambia entre un tema y otro: el fondo, las tintas y los acentos.
pub struct Tema {
    /// Viñeta: el color del centro y el de los bordes.
    centro: Rgb,
    borde: Rgb,
    /// La nebulosa (o las manchas del papel): dos tintes y cuánto se notan.
    nubes: [Rgb; 2],
    nube: f32,
    /// El cielo cambia de tono muy despacio.
    deriva: bool,
    /// Grano: un ruido fijo, carácter a carácter, como la textura del papel.
    grano: f32,
    /// Seis colores que recorre el significado (ver `paleta`).
    paleta: [Rgb; 6],
    /// Hacia dónde va una palabra recién nacida: luz en la noche, tinta en el papel.
    recien: Rgb,
    /// La frase leída, el cursor, la firma.
    acento: Rgb,
    /// El verso.
    texto: Rgb,
    /// Lo secundario: las palabras de origen, la frase de abajo.
    tenue: Rgb,
    polvo: Rgb,
    /// La franja sobre la que se lee el verso en la galería.
    franja: Rgb,
    marco: Rgb,
    halo: f32,
    /// Cuánto se apagan las palabras al envejecer (1: lo normal).
    vejez: f32,
}

/// Noche: violeta en el centro, casi negro en los bordes, y palabras de colores pastel.
pub static NOCHE: Tema = Tema {
    centro: (17.0, 15.0, 28.0),
    borde: (5.0, 6.0, 10.0),
    nubes: [(52.0, 40.0, 92.0), (22.0, 58.0, 70.0)],
    nube: 0.07,
    deriva: true,
    grano: 0.0,
    // Cielo, lavanda, rosa, melocotón, arena, menta.
    paleta: [
        (125.0, 205.0, 250.0),
        (176.0, 152.0, 250.0),
        (242.0, 128.0, 186.0),
        (250.0, 160.0, 120.0),
        (238.0, 212.0, 140.0),
        (120.0, 226.0, 190.0),
    ],
    recien: (255.0, 250.0, 240.0),
    acento: (255.0, 209.0, 102.0),
    texto: (252.0, 248.0, 238.0),
    tenue: (128.0, 138.0, 160.0),
    polvo: (150.0, 160.0, 200.0),
    franja: (2.0, 2.0, 5.0),
    marco: (34.0, 38.0, 50.0),
    halo: 0.045,
    vejez: 1.0,
};

/// Papel: crema, más viejo hacia los bordes, con manchas, y palabras en tintas.
pub static PAPEL: Tema = Tema {
    centro: (249.0, 245.0, 234.0),
    borde: (234.0, 223.0, 199.0),
    nubes: [(222.0, 196.0, 150.0), (200.0, 206.0, 196.0)],
    nube: 0.08,
    deriva: false,
    grano: 0.8,
    // Azul de Prusia, violeta, granate, siena, ocre, verde botella.
    paleta: [
        (28.0, 60.0, 116.0),
        (78.0, 52.0, 124.0),
        (132.0, 30.0, 60.0),
        (150.0, 68.0, 28.0),
        (124.0, 92.0, 16.0),
        (20.0, 92.0, 74.0),
    ],
    recien: (24.0, 20.0, 18.0),
    acento: (190.0, 56.0, 36.0),
    texto: (36.0, 30.0, 26.0),
    tenue: (128.0, 114.0, 94.0),
    polvo: (150.0, 132.0, 104.0),
    franja: (250.0, 246.0, 236.0),
    marco: (200.0, 186.0, 160.0),
    halo: 0.06,
    vejez: 0.45,
};

pub fn es_papel(tema: &Tema) -> bool {
    std::ptr::eq(tema, &PAPEL)
}

pub fn otro_tema(tema: &Tema) -> &'static Tema {
    if es_papel(tema) {
        &NOCHE
    } else {
        &PAPEL
    }
}

// ── La vista ────────────────────────────────────────────────────────────────

pub struct Vista {
    pub t: &'static Textos,
    pub tema: &'static Tema,
    /// Modo galería: solo el tablero, a pantalla completa, y el verso en el centro.
    pub galeria: bool,
    pub pausa: bool,
    pub ms: u64,
    pub aviso: Option<String>,
    /// Cuándo se puso el aviso: en la galería se desvanece a los pocos segundos.
    pub aviso_desde: Instant,
    /// Estado del poeta en una línea ("qwen2.5:1.5b · escribiendo").
    pub poeta: String,
    /// Paso de la frase que el poeta está versificando ahora mismo.
    pub encargada: Option<u64>,
    /// Último verso: (palabras del tablero, verso, cuándo llegó).
    pub verso: Option<(String, String, Instant)>,
    /// En la galería, un verso que llegó mientras se mostraba otro: espera su turno.
    pub verso_en_cola: Option<(String, String)>,
}

impl Vista {
    pub fn avisar(&mut self, texto: String) {
        self.aviso = Some(texto);
        self.aviso_desde = Instant::now();
    }

    /// Si hay un verso en escena, o acaba de irse y el tablero aún respira.
    fn ocupada(&self) -> bool {
        self.verso
            .as_ref()
            .is_some_and(|(_, v, c)| c.elapsed().as_secs_f32() < duracion(v) + RESPIRO_S)
    }

    /// Un verso nuevo. En la galería no interrumpe al que se está leyendo.
    pub fn recibir_verso(&mut self, origen: String, texto: String) {
        if self.galeria && self.ocupada() {
            self.verso_en_cola = Some((origen, texto));
        } else {
            self.verso = Some((origen, texto, Instant::now()));
        }
    }

    /// Pasa a escena el verso en cola cuando termina el anterior.
    pub fn al_dia(&mut self) {
        if !self.ocupada() {
            if let Some((o, v)) = self.verso_en_cola.take() {
                self.verso = Some((o, v, Instant::now()));
            }
        }
    }
}

/// Lo que dura la escena de un verso, en segundos.
fn duracion(verso: &str) -> f32 {
    let n = verso.chars().count() as f32;
    EMPIEZA_S + n / LETRAS_POR_S + TINTA_S + 6.0 + 2.5
}

/// Segundos de tablero limpio entre un verso y el siguiente.
const RESPIRO_S: f32 = 6.0;

/// En la galería, el verso aparece a este ritmo, letra a letra, como tinta que se seca.
const LETRAS_POR_S: f32 = 20.0;
/// Lo que tarda cada letra en llegar de transparente a entera.
const TINTA_S: f32 = 0.7;
/// Cuándo empieza la primera letra, mientras el tablero se apaga.
const EMPIEZA_S: f32 = 1.0;

/// Cómo va la escena de un verso en la galería, `s` segundos después de llegar:
/// (cuánto se apaga el tablero, opacidad del texto), o `None` si ya acabó.
fn escena(verso: &str, s: f32) -> Option<(f32, f32)> {
    let (entra, sale) = (1.2, 2.5);
    let fin_texto = duracion(verso) - sale;
    if s > fin_texto + sale {
        return None;
    }
    let salida = 1.0 - suave((s - fin_texto) / sale);
    Some((suave(s / entra) * salida, salida))
}

// ── Color ───────────────────────────────────────────────────────────────────

/// El color de un tono semántico (0..360): recorre la paleta del tema, así que
/// significados vecinos comparten color.
fn paleta(tema: &Tema, tono: f32) -> Rgb {
    let x = tono.rem_euclid(360.0) / 60.0;
    let i = x.floor() as usize % 6;
    mezcla(tema.paleta[i], tema.paleta[(i + 1) % 6], suave(x.fract()))
}

/// Apaga un color hacia el gris y hacia el fondo `bg`: `sat` 1 lo deja igual, `luz` 1 también.
fn apagar(c: Rgb, sat: f32, luz: f32, bg: Rgb) -> Rgb {
    let gris = (c.0 + c.1 + c.2) / 3.0;
    let s = mezcla((gris, gris, gris), c, sat);
    mezcla(bg, s, luz)
}

fn mezcla(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    (
        a.0 + (b.0 - a.0) * t,
        a.1 + (b.1 - a.1) * t,
        a.2 + (b.2 - a.2) * t,
    )
}

fn color(c: Rgb) -> Color {
    Color::Rgb(c.0 as u8, c.1 as u8, c.2 as u8)
}

fn suave(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Un número fijo entre -1 y 1 para cada carácter de la pantalla: el grano.
fn ruido(px: u16, py: u16) -> f32 {
    let mut h = (px as u32).wrapping_mul(374_761_393) ^ (py as u32).wrapping_mul(668_265_263);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 32_767.5 - 1.0
}

/// El fondo en el punto (u, v) del lienzo, ambos en 0..1: una viñeta del centro a los
/// bordes, una nebulosa (o unas manchas) que deriva despacio, y el grano.
fn fondo(tema: &Tema, u: f32, v: f32, reloj: f32, grano: f32) -> Rgb {
    let (dx, dy) = ((u - 0.5) * 2.0, (v - 0.5) * 2.0);
    let d = (dx * dx + dy * dy).sqrt();
    let centro = suave((1.35 - d) / 1.15);
    let mut c = tema.centro;
    if tema.deriva {
        // Violeta, añil, ciruela: un ciclo de varios minutos.
        let k = 0.5 + 0.5 * (reloj * 0.021).sin();
        let k2 = 0.5 + 0.5 * (reloj * 0.013 + 1.7).sin();
        c = mezcla(
            mezcla(c, (11.0, 17.0, 32.0), k * 0.7),
            (22.0, 13.0, 27.0),
            k2 * 0.4,
        );
    }
    let base = mezcla(tema.borde, c, centro);
    let r = reloj * 0.035;
    let ola =
        (u * 3.1 + r + (v * 2.3 - r * 0.8).sin() * 1.7).sin() * (v * 2.6 - r * 0.6 + u * 1.3).sin();
    let nube = (0.5 + 0.5 * ola).powf(2.2);
    let tinte = mezcla(
        tema.nubes[0],
        tema.nubes[1],
        0.5 + 0.5 * (u * 2.0 + v * 1.5 + r * 0.5).sin(),
    );
    let c = mezcla(base, tinte, nube * tema.nube * (0.35 + 0.65 * centro));
    let g = grano * tema.grano;
    (c.0 + g, c.1 + g, c.2 + g * 0.9)
}

/// Cuánto brilla el halo de una palabra según su edad: aparece al nacer y se apaga en unos pasos.
fn halo(edad: u16, t: f32) -> f32 {
    let e = edad as f32 + t;
    if e < 0.6 {
        suave(e / 0.6)
    } else {
        (-(e - 0.6) * 0.8).exp()
    }
}

// ── Texto ───────────────────────────────────────────────────────────────────

fn centrar(s: &str, ancho: usize) -> String {
    let t: String = s.chars().take(ancho - 1).collect();
    let n = t.chars().count();
    let izq = (ancho - n) / 2;
    format!("{}{}{}", " ".repeat(izq), t, " ".repeat(ancho - n - izq))
}

/// Parte un texto en líneas de como mucho `ancho` caracteres, por palabras.
fn partir(texto: &str, ancho: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    for w in texto.split_whitespace() {
        let ultima = out.last_mut().unwrap();
        if !ultima.is_empty() && ultima.chars().count() + 1 + w.chars().count() > ancho {
            out.push(w.to_string());
        } else {
            if !ultima.is_empty() {
                ultima.push(' ');
            }
            ultima.push_str(w);
        }
    }
    out
}

/// Dónde se escribe la palabra de la celda `i` y qué se escribe: una palabra más larga
/// que su celda se extiende sobre las vecinas vacías, y solo se acorta si no cabe.
fn colocar(m: &Mundo, i: usize, palabra: &str) -> (isize, String) {
    let n = palabra.chars().count();
    let ancho = ANCHO_CELDA as isize;
    if n < ANCHO_CELDA {
        return ((ancho - n as isize) / 2, palabra.to_string());
    }
    let x = i % m.ancho;
    let libre = |j: usize| m.celdas[j].is_none() && m.fantasmas[j].is_none();
    let izq = x > 0 && libre(i - 1);
    let der = x + 1 < m.ancho && libre(i + 1);
    match (izq, der) {
        (true, true) => ((ancho - n as isize) / 2, palabra.to_string()),
        (false, true) => (0, palabra.to_string()),
        (true, false) => (ancho - 1 - n as isize, palabra.to_string()),
        (false, false) => {
            let corta: String = palabra.chars().take(ANCHO_CELDA - 2).collect();
            (0, corta + "…")
        }
    }
}

/// Escribe `spans` centrados en la fila `y` de `area`, sin tocar el fondo.
fn centrado(buf: &mut Buffer, area: Rect, y: u16, spans: Vec<Span<'_>>) {
    let line = Line::from(spans);
    let w = (line.width() as u16).min(area.width);
    let x = area.x + (area.width - w) / 2;
    buf.set_line(x, y, &line, w);
}

// ── El tablero ──────────────────────────────────────────────────────────────

pub fn tamano_tablero(area: Rect, galeria: bool) -> (usize, usize) {
    let (w, h) = if galeria {
        (
            area.width.saturating_sub(4) as usize / ANCHO_CELDA,
            area.height.saturating_sub(MARGEN_GALERIA) as usize,
        )
    } else {
        (
            area.width.saturating_sub(ANCHO_PANEL + 4) as usize / ANCHO_CELDA,
            area.height.saturating_sub(ALTO_VERSO + 4) as usize,
        )
    };
    (w.max(6), h.max(6))
}

/// Pinta el tablero en `lienzo` (con su fondo), con la rejilla empezando en (`ox`, `oy`).
/// `atenuar` (0..1) lo apaga, para que se lea el verso de la galería.
#[allow(clippy::too_many_arguments)]
fn pintar_tablero(
    buf: &mut Buffer,
    tema: &Tema,
    lienzo: Rect,
    (ox, oy): (u16, u16),
    m: &Mundo,
    lex: &Lexico,
    t: f32,
    reloj: f32,
    atenuar: f32,
) {
    let (lw, lh) = (lienzo.width as usize, lienzo.height as usize);
    if lw == 0 || lh == 0 {
        return;
    }
    // El fondo, y encima los halos.
    let mut bg: Vec<Rgb> = Vec::with_capacity(lw * lh);
    for py in 0..lh {
        for px in 0..lw {
            let grano = ruido(lienzo.x + px as u16, lienzo.y + py as u16);
            bg.push(fondo(
                tema,
                (px as f32 + 0.5) / lw as f32,
                (py as f32 + 0.5) / lh as f32,
                reloj,
                grano,
            ));
        }
    }
    let luz_halos = 1.0 - 0.65 * atenuar;
    let ancho = ANCHO_CELDA as f32;
    for y in 0..m.alto {
        for x in 0..m.ancho {
            let i = y * m.ancho + x;
            let Some(c) = m.celdas[i] else { continue };
            let (tinte, fuerza) = if m.resaltadas.contains(&i) {
                (tema.acento, tema.halo * 0.8)
            } else if c.edad < 4 {
                (
                    paleta(tema, lex.tono[c.palabra as usize]),
                    tema.halo * halo(c.edad, t),
                )
            } else {
                continue;
            };
            let fuerza = fuerza * luz_halos;
            if fuerza < 0.01 {
                continue;
            }
            let cx = (ox - lienzo.x) as f32 + x as f32 * ancho + ancho / 2.0;
            let cy = (oy - lienzo.y) as f32 + y as f32;
            let (rx, ry) = (ancho * 1.6, 4.0);
            let (x0, x1) = (
                (cx - rx).max(0.0) as usize,
                ((cx + rx) as usize).min(lw - 1),
            );
            let (y0, y1) = (
                (cy - ry).max(0.0) as usize,
                ((cy + ry) as usize).min(lh - 1),
            );
            for py in y0..=y1 {
                for px in x0..=x1 {
                    let (dx, dy) = (
                        (px as f32 + 0.5 - cx) / (ancho * 0.8),
                        (py as f32 - cy) / 1.7,
                    );
                    let w = (-(dx * dx + dy * dy)).exp();
                    let k = py * lw + px;
                    bg[k] = mezcla(bg[k], tinte, fuerza * w);
                }
            }
        }
    }
    for py in 0..lh {
        for px in 0..lw {
            if let Some(cell) = buf.cell_mut((lienzo.x + px as u16, lienzo.y + py as u16)) {
                cell.reset();
                cell.set_bg(color(bg[py * lw + px]));
            }
        }
    }

    // Las palabras.
    let aparecer = suave(t / 0.5);
    let vivo = 1.0 - 0.55 * atenuar;
    let (izquierda, derecha) = (lienzo.x as isize, (lienzo.x + lienzo.width) as isize);
    for y in 0..m.alto {
        let py = oy + y as u16;
        for x in 0..m.ancho {
            let i = y * m.ancho + x;
            let px = ox + (x * ANCHO_CELDA) as u16;
            let local = {
                let (bx, by) = (
                    (px - lienzo.x) as usize + ANCHO_CELDA / 2,
                    (py - lienzo.y) as usize,
                );
                if bx < lw && by < lh {
                    bg[by * lw + bx]
                } else {
                    tema.borde
                }
            };
            let fase = (i as f32 * 2.399).sin() * 3.0;
            let respira = 0.9 + 0.1 * (reloj * 1.3 + fase).sin();
            let (inicio, texto, rgb, negrita) = if let Some(c) = m.celdas[i] {
                let p = c.palabra as usize;
                let edad = c.edad.min(40) as f32;
                // Recién nacida: sale del fondo con el tono del tema (luz o tinta).
                // Después toma su color y, con los años, se va apagando.
                let base = paleta(tema, lex.tono[p]);
                let (rgb, alfa) = if c.edad == 0 {
                    (mezcla(base, tema.recien, 1.0 - aparecer * 0.45), aparecer)
                } else {
                    (
                        apagar(
                            base,
                            1.0 - edad * 0.011 * tema.vejez,
                            (1.0 - edad * 0.008 * tema.vejez) * respira,
                            local,
                        ),
                        1.0,
                    )
                };
                let resaltada = m.resaltadas.contains(&i);
                let rgb = if resaltada {
                    mezcla(rgb, tema.acento, 0.55)
                } else {
                    rgb
                };
                let (inicio, texto) = colocar(m, i, &lex.palabras[p]);
                (
                    inicio,
                    texto,
                    mezcla(local, rgb, alfa * vivo),
                    c.edad == 0 || resaltada,
                )
            } else if let Some(p) = m.fantasmas[i] {
                // La que acaba de morir se desvanece.
                let rgb = apagar(paleta(tema, lex.tono[p as usize]), 0.3, 0.6, local);
                (
                    0,
                    centrar(&lex.palabras[p as usize], ANCHO_CELDA),
                    mezcla(local, rgb, (1.0 - aparecer) * 0.8 * vivo),
                    false,
                )
            } else if (fase * 917.0).sin().abs() < 0.05 {
                // Polvo: puntos casi invisibles que titilan en el vacío.
                let brillo = 0.16 + 0.12 * (reloj * 0.6 + fase * 5.0).sin();
                (
                    0,
                    centrar("·", ANCHO_CELDA),
                    mezcla(local, tema.polvo, brillo * vivo),
                    false,
                )
            } else {
                continue;
            };
            for (k, ch) in texto.chars().enumerate() {
                let cx = px as isize + inicio + k as isize;
                if ch == ' ' || cx < izquierda || cx >= derecha {
                    continue;
                }
                if let Some(cell) = buf.cell_mut((cx as u16, py)) {
                    cell.set_char(ch);
                    cell.set_fg(color(rgb));
                    if negrita {
                        cell.set_style(Style::new().add_modifier(Modifier::BOLD));
                    }
                }
            }
        }
    }
}

// ── Las dos vistas ──────────────────────────────────────────────────────────

/// `t`: cuánto llevamos de la transición entre el paso anterior y este (0..1).
/// `reloj`: segundos desde que arrancó, para la respiración de las palabras.
pub fn dibujar(f: &mut Frame, m: &Mundo, lex: &Lexico, vista: &Vista, t: f32, reloj: f32) {
    if vista.galeria {
        dibujar_galeria(f, m, lex, vista, t, reloj);
    } else {
        dibujar_panel(f, m, lex, vista, t, reloj);
    }
}

/// La galería: el tablero a pantalla completa, sin marcos. Cuando llega un verso, el
/// tablero se apaga y el verso aparece en el centro, letra a letra; luego todo vuelve.
fn dibujar_galeria(f: &mut Frame, m: &Mundo, lex: &Lexico, vista: &Vista, t: f32, reloj: f32) {
    let tema = vista.tema;
    let area = f.area();
    let ancho_tab = (m.ancho * ANCHO_CELDA) as u16;
    let ox = area.x + area.width.saturating_sub(ancho_tab) / 2;
    let oy = area.y + 1;
    let escena_ahora = vista.verso.as_ref().and_then(|(o, v, c)| {
        let s = c.elapsed().as_secs_f32();
        escena(v, s).map(|e| (o, v, s, e))
    });
    let atenuar = escena_ahora.map_or(0.0, |(_, _, _, (a, _))| a);
    let buf = f.buffer_mut();
    pintar_tablero(buf, tema, area, (ox, oy), m, lex, t, reloj, atenuar);

    // El verso, sobre una franja que se funde con el fondo.
    if let Some((origen, verso, s, (a, opacidad))) = escena_ahora {
        let lineas = partir(
            verso,
            (area.width as usize).saturating_sub(16).clamp(20, 72),
        );
        let medio = area.y + area.height / 2;
        let alto = lineas.len() as u16 + 3;
        let arriba = medio.saturating_sub(alto / 2 + 1);
        for py in area.y..area.y + area.height {
            let d = (py as f32 - (arriba as f32 + alto as f32 / 2.0)) / (alto as f32 * 0.5 + 2.0);
            let k = a * 0.8 * (-(d * d) * 2.2).exp();
            for px in area.x..area.x + area.width {
                if let Some(cell) = buf.cell_mut((px, py)) {
                    if let Color::Rgb(r, g, b) = cell.bg {
                        cell.set_bg(color(mezcla(
                            (r as f32, g as f32, b as f32),
                            tema.franja,
                            k,
                        )));
                    }
                    if let Color::Rgb(r, g, b) = cell.fg {
                        cell.set_fg(color(mezcla(
                            (r as f32, g as f32, b as f32),
                            tema.franja,
                            k * 0.9,
                        )));
                    }
                }
            }
        }
        // Bajo el texto, nada del tablero: ni letras ni negritas.
        // Por celdas enteras, para no dejar trozos de palabras.
        let ancho_texto = lineas.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16 + 8;
        let celda = ANCHO_CELDA as u16;
        let x0 = area.x + area.width.saturating_sub(ancho_texto) / 2;
        let x0 = if x0 > ox {
            ox + (x0 - ox) / celda * celda
        } else {
            area.x
        };
        let x1 = area.x + (area.width + ancho_texto) / 2;
        let x1 =
            (ox + (x1.saturating_sub(ox)).div_ceil(celda) * celda + 2).min(area.x + area.width);
        for py in arriba.saturating_sub(1)..arriba + alto {
            for px in x0.saturating_sub(2)..x1 {
                if let Some(cell) = buf.cell_mut((px, py)) {
                    let bg = cell.bg;
                    cell.reset();
                    cell.set_bg(bg);
                }
            }
        }
        let palabras = origen
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("   ·   ");
        let gris = color(mezcla(tema.franja, tema.tenue, opacidad * suave(s / 1.2)));
        centrado(
            buf,
            area,
            arriba,
            vec![Span::styled(palabras, Style::new().fg(gris))],
        );
        // Cada letra llega de transparente a entera, un poco después que la anterior.
        let mut antes = 0usize;
        for (j, l) in lineas.iter().enumerate() {
            let base = antes;
            antes += l.chars().count() + 1;
            let spans: Vec<Span> = l
                .chars()
                .enumerate()
                .map(|(k, ch)| {
                    let llega = EMPIEZA_S + (base + k) as f32 / LETRAS_POR_S;
                    let alfa = suave((s - llega) / TINTA_S) * opacidad;
                    let c = color(mezcla(tema.franja, tema.texto, alfa));
                    Span::styled(
                        ch.to_string(),
                        Style::new().fg(c).add_modifier(Modifier::ITALIC),
                    )
                })
                .collect();
            centrado(buf, area, arriba + 2 + j as u16, spans);
        }
    }

    // Abajo: lo que dice el tablero, la firma y, un momento, los avisos.
    let abajo = area.y + area.height.saturating_sub(2);
    let tenue = Style::new().fg(color(mezcla(tema.borde, tema.tenue, 0.7)));
    if escena_ahora.is_none() {
        if let Some(fr) = m.frases.front() {
            let mut spans = vec![Span::styled(
                fr.texto
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join("  ·  "),
                tenue,
            )];
            if vista.encargada == Some(fr.paso) {
                spans.push(Span::styled(
                    "  …",
                    Style::new().fg(color(mezcla(tema.borde, tema.acento, 0.6))),
                ));
            }
            centrado(buf, area, abajo, spans);
        }
    }
    let firma = Line::from(Span::styled(
        "verbia",
        Style::new().fg(color(mezcla(tema.borde, tema.acento, 0.45))),
    ));
    buf.set_line(area.x + area.width.saturating_sub(9), abajo, &firma, 7);
    if let Some(aviso) = &vista.aviso {
        let s = vista.aviso_desde.elapsed().as_secs_f32();
        let o = 1.0 - suave((s - 2.5) / 1.5);
        if o > 0.0 {
            let c = color(mezcla(tema.borde, tema.acento, o * 0.85));
            buf.set_line(
                area.x + 2,
                abajo,
                &Line::from(Span::styled(aviso.clone(), Style::new().fg(c))),
                area.width / 2,
            );
        }
    }
}

fn bloque(tema: &Tema, titulo: Option<Line<'static>>) -> Block<'static> {
    let b = Block::new()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(color(tema.marco)))
        .style(Style::new().bg(color(fondo_panel(tema))));
    match titulo {
        Some(t) => b.title(t),
        None => b,
    }
}

fn fondo_panel(tema: &Tema) -> Rgb {
    mezcla(tema.borde, tema.centro, 0.25)
}

/// La vista con panel: el tablero, la banda del verso y, a la derecha, los datos y las frases.
fn dibujar_panel(f: &mut Frame, m: &Mundo, lex: &Lexico, vista: &Vista, t: f32, reloj: f32) {
    let tema = vista.tema;
    let [izq, panel] =
        Layout::horizontal([Constraint::Min(30), Constraint::Length(ANCHO_PANEL)]).areas(f.area());
    let [tab, verso] =
        Layout::vertical([Constraint::Min(8), Constraint::Length(ALTO_VERSO)]).areas(izq);
    let fondo = fondo_panel(tema);
    let gris = Style::new().fg(color(tema.tenue));
    let blanco = Style::new().fg(color(tema.texto));
    let oro = Style::new().fg(color(tema.acento));
    let apagado = Style::new().fg(color(mezcla(fondo, tema.tenue, 0.8)));
    let cursiva = Style::new()
        .fg(color(tema.texto))
        .add_modifier(Modifier::ITALIC);

    // ── El tablero ──────────────────────────────────────────────────────────
    let titulo = Line::from(vec![
        Span::styled(" verbia ", oro.add_modifier(Modifier::BOLD)),
        Span::styled(vista.t.subtitulo, gris),
    ]);
    let marco = bloque(tema, Some(titulo));
    let dentro = marco.inner(tab);
    f.render_widget(marco, tab);
    let ancho_tab = (m.ancho * ANCHO_CELDA) as u16;
    let ox = dentro.x + dentro.width.saturating_sub(ancho_tab) / 2;
    pintar_tablero(
        f.buffer_mut(),
        tema,
        dentro,
        (ox, dentro.y),
        m,
        lex,
        t,
        reloj,
        0.0,
    );

    // ── El verso ────────────────────────────────────────────────────────────
    let mut v_lineas: Vec<Line> = vec![Line::from("")];
    match &vista.verso {
        Some((origen, texto, cuando)) => {
            let visibles = (cuando.elapsed().as_secs_f32() * 32.0) as usize;
            let mostrado: String = texto.chars().take(visibles).collect();
            let cursor = if visibles < texto.chars().count() {
                "▌"
            } else {
                ""
            };
            v_lineas.push(Line::from(Span::styled(
                origen.split_whitespace().collect::<Vec<_>>().join("  ·  "),
                gris,
            )));
            v_lineas.push(Line::from(""));
            v_lineas.push(Line::from(vec![
                Span::styled(mostrado, cursiva),
                Span::styled(cursor, oro),
            ]));
        }
        None => {
            let txt = match m.frases.front() {
                Some(fr) => fr
                    .texto
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join("  ·  "),
                None => "…".into(),
            };
            v_lineas.push(Line::from(Span::styled(txt, gris)));
            v_lineas.push(Line::from(""));
            v_lineas.push(Line::from(Span::styled(vista.t.esperando_poeta, apagado)));
        }
    }
    f.render_widget(
        Paragraph::new(v_lineas)
            .alignment(Alignment::Center)
            .block(bloque(tema, None)),
        verso,
    );

    // ── El panel ────────────────────────────────────────────────────────────
    let dato = |k: &str, v: String| {
        Line::from(vec![
            Span::styled(format!("{k:<13}"), gris),
            Span::styled(v, blanco),
        ])
    };
    let mut p: Vec<Line> = vec![
        dato(vista.t.paso, m.paso.to_string()),
        dato(vista.t.poblacion, m.poblacion().to_string()),
        dato(
            vista.t.nacen_mueren,
            format!("+{} / -{}", m.nacimientos, m.muertes),
        ),
        dato(vista.t.temperatura, format!("{:.1}", m.temperatura)),
        dato(
            vista.t.ritmo,
            if vista.pausa {
                vista.t.en_pausa.into()
            } else {
                format!("{:.1} {}", vista.ms as f32 / 1000.0, vista.t.s_por_paso)
            },
        ),
        dato(vista.t.poeta, vista.poeta.clone()),
        Line::from(""),
        Line::from(Span::styled(
            vista.t.tablero_dice,
            oro.add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];
    let ancho_texto = ANCHO_PANEL.saturating_sub(10) as usize;
    let limite = panel.height.saturating_sub(13) as usize;
    for fr in m.frases.iter() {
        let mut b: Vec<Line> = Vec::new();
        for (j, l) in partir(&fr.texto, ancho_texto).into_iter().enumerate() {
            let num = if j == 0 {
                format!("{:>4}  ", fr.paso)
            } else {
                "      ".to_string()
            };
            b.push(Line::from(vec![
                Span::styled(num, apagado),
                Span::styled(l, apagado),
            ]));
        }
        if let Some(v) = &fr.verso {
            for l in partir(v, ancho_texto) {
                b.push(Line::from(vec![
                    Span::raw("      "),
                    Span::styled(l, cursiva),
                ]));
            }
        } else if vista.encargada == Some(fr.paso) {
            b.push(Line::from(vec![
                Span::raw("      "),
                Span::styled(vista.t.poeta_escribe, oro),
            ]));
        }
        b.push(Line::from(""));
        if p.len() + b.len() > limite {
            break;
        }
        p.extend(b);
    }
    while p.len() < limite {
        p.push(Line::from(""));
    }
    p.push(match &vista.aviso {
        Some(a) => Line::from(Span::styled(a.clone(), oro)),
        None => Line::from(""),
    });
    for (k, d) in vista.t.teclas {
        p.push(Line::from(vec![
            Span::styled(format!("{k:>8}  "), blanco),
            Span::styled(d, gris),
        ]));
    }
    f.render_widget(
        Paragraph::new(p).block(bloque(tema, None).padding(Padding::new(1, 1, 0, 0))),
        panel,
    );
}
