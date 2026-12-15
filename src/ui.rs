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

const FONDO: (f32, f32, f32) = (7.0, 8.0, 13.0);
const ORO: (f32, f32, f32) = (255.0, 209.0, 102.0);

pub struct Vista {
    pub t: &'static Textos,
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

    /// Un verso nuevo. En la galería no interrumpe al que se está leyendo.
    pub fn recibir_verso(&mut self, origen: String, texto: String) {
        if self.galeria && self.verso.as_ref().is_some_and(|(_, v, c)| escena(v, c.elapsed().as_secs_f32()).is_some()) {
            self.verso_en_cola = Some((origen, texto));
        } else {
            self.verso = Some((origen, texto, Instant::now()));
        }
    }

    /// Pasa a escena el verso en cola cuando termina el anterior.
    pub fn al_dia(&mut self) {
        let libre = match &self.verso {
            Some((_, v, c)) => escena(v, c.elapsed().as_secs_f32()).is_none(),
            None => true,
        };
        if libre {
            if let Some((o, v)) = self.verso_en_cola.take() {
                self.verso = Some((o, v, Instant::now()));
            }
        }
    }
}

/// Velocidad a la que se escribe el verso, en letras por segundo.
const LETRAS_POR_S: f32 = 32.0;

/// Cómo va la escena de un verso en la galería, `s` segundos después de llegar:
/// (cuánto se atenúa el tablero, letras visibles, opacidad del texto), o `None` si ya acabó.
fn escena(verso: &str, s: f32) -> Option<(f32, usize, f32)> {
    let n = verso.chars().count() as f32;
    let escribir = n / LETRAS_POR_S;
    let (entra, empieza, queda, sale) = (0.9, 0.7, 7.0, 2.8);
    let fin_texto = empieza + escribir + queda;
    if s > fin_texto + sale {
        return None;
    }
    let salida = 1.0 - suave((s - fin_texto) / sale);
    let atenuar = suave(s / entra) * salida;
    let visibles = ((s - empieza).max(0.0) * LETRAS_POR_S) as usize;
    Some((atenuar, visibles, salida))
}

type Rgb = (f32, f32, f32);

#[allow(dead_code)]
fn hsv(h: f32, s: f32, v: f32) -> Rgb {
    let c = v * s;
    let hp = (h.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    ((r + m) * 255.0, (g + m) * 255.0, (b + m) * 255.0)
}

/// Paleta cíclica escogida a mano: cielo, lavanda, rosa, melocotón, arena, menta.
/// El tono semántico (0..360) recorre la rueda, así que significados vecinos
/// comparten color, pero sin los verdes y amarillos sucios del HSV puro.
const PALETA: [Rgb; 6] = [
    (125.0, 205.0, 250.0),
    (176.0, 152.0, 250.0),
    (242.0, 128.0, 186.0),
    (250.0, 160.0, 120.0),
    (238.0, 212.0, 140.0),
    (120.0, 226.0, 190.0),
];

fn paleta(tono: f32) -> Rgb {
    let x = tono.rem_euclid(360.0) / 60.0;
    let i = x.floor() as usize % 6;
    mezcla(PALETA[i], PALETA[(i + 1) % 6], suave(x.fract()))
}

/// Apaga un color hacia el gris y hacia el fondo `bg`: `sat` 1 lo deja igual, `luz` 1 también.
fn apagar(c: Rgb, sat: f32, luz: f32, bg: Rgb) -> Rgb {
    let gris = (c.0 + c.1 + c.2) / 3.0;
    let s = mezcla((gris, gris, gris), c, sat);
    mezcla(bg, s, luz)
}

fn sumar(a: Rgb, b: Rgb, k: f32) -> Rgb {
    ((a.0 + b.0 * k).min(255.0), (a.1 + b.1 * k).min(255.0), (a.2 + b.2 * k).min(255.0))
}

/// El fondo con profundidad en el punto (u, v) del lienzo, ambos en 0..1: una viñeta
/// que va del violeta noche del centro al casi negro de los bordes, y una nebulosa
/// muy tenue que deriva despacio.
fn fondo(u: f32, v: f32, reloj: f32) -> Rgb {
    let (dx, dy) = ((u - 0.5) * 2.0, (v - 0.5) * 2.0);
    let d = (dx * dx + dy * dy).sqrt();
    let centro = suave((1.35 - d) / 1.15);
    let base = mezcla((3.0, 4.0, 7.0), (21.0, 17.0, 33.0), centro);
    let r = reloj * 0.035;
    let ola = (u * 3.1 + r + (v * 2.3 - r * 0.8).sin() * 1.7).sin() * (v * 2.6 - r * 0.6 + u * 1.3).sin();
    let nube = (0.5 + 0.5 * ola).powf(2.2);
    let tinte = mezcla((70.0, 48.0, 120.0), (24.0, 74.0, 86.0), 0.5 + 0.5 * (u * 2.0 + v * 1.5 + r * 0.5).sin());
    sumar(base, tinte, nube * 0.16 * (0.35 + 0.65 * centro))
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

fn mezcla(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t)
}

fn color(c: Rgb) -> Color {
    Color::Rgb(c.0 as u8, c.1 as u8, c.2 as u8)
}

fn suave(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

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

pub fn tamano_tablero(area: Rect, galeria: bool) -> (usize, usize) {
    let (w, h) = if galeria {
        (area.width.saturating_sub(4) as usize / ANCHO_CELDA, area.height.saturating_sub(MARGEN_GALERIA) as usize)
    } else {
        (
            area.width.saturating_sub(ANCHO_PANEL + 4) as usize / ANCHO_CELDA,
            area.height.saturating_sub(ALTO_VERSO + 4) as usize,
        )
    };
    (w.max(6), h.max(6))
}

/// Filas que la galería deja libres: una arriba y tres abajo, para la frase y la firma.
const MARGEN_GALERIA: u16 = 4;

fn bloque(titulo: Option<Line<'static>>) -> Block<'static> {
    let b = Block::new()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(Color::Rgb(34, 38, 50)))
        .style(Style::new().bg(color(FONDO)));
    match titulo {
        Some(t) => b.title(t),
        None => b,
    }
}

/// Pinta el tablero en `lienzo` (fondo con profundidad incluido), con la rejilla empezando
/// en (`ox`, `oy`). `atenuar` (0..1) lo apaga, para que se lea el verso de la galería.
#[allow(clippy::too_many_arguments)]
fn pintar_tablero(
    buf: &mut Buffer,
    lienzo: Rect,
    (ox, oy): (u16, u16),
    m: &Mundo,
    lex: &Lexico,
    t: f32,
    reloj: f32,
    atenuar: f32,
) -> Vec<Rgb> {
    let (lw, lh) = (lienzo.width as usize, lienzo.height as usize);
    if lw == 0 || lh == 0 {
        return Vec::new();
    }
    // El fondo, y encima los halos.
    let mut bg: Vec<Rgb> = Vec::with_capacity(lw * lh);
    for py in 0..lh {
        for px in 0..lw {
            bg.push(fondo((px as f32 + 0.5) / lw as f32, (py as f32 + 0.5) / lh as f32, reloj));
        }
    }
    let luz_halos = 1.0 - 0.65 * atenuar;
    let ancho = ANCHO_CELDA as f32;
    for y in 0..m.alto {
        for x in 0..m.ancho {
            let i = y * m.ancho + x;
            let Some(c) = m.celdas[i] else { continue };
            let (tinte, fuerza) = if m.resaltadas.contains(&i) {
                (ORO, 0.07)
            } else if c.edad < 4 {
                (paleta(lex.tono[c.palabra as usize]), 0.085 * halo(c.edad, t))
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
            let (x0, x1) = ((cx - rx).max(0.0) as usize, ((cx + rx) as usize).min(lw - 1));
            let (y0, y1) = ((cy - ry).max(0.0) as usize, ((cy + ry) as usize).min(lh - 1));
            for py in y0..=y1 {
                for px in x0..=x1 {
                    let (dx, dy) = ((px as f32 + 0.5 - cx) / (ancho * 0.8), (py as f32 - cy) / 1.7);
                    let w = (-(dx * dx + dy * dy)).exp();
                    let k = py * lw + px;
                    bg[k] = sumar(bg[k], tinte, fuerza * w);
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
    let vivo = 1.0 - 0.8 * atenuar;
    for y in 0..m.alto {
        let py = oy + y as u16;
        for x in 0..m.ancho {
            let i = y * m.ancho + x;
            let px = ox + (x * ANCHO_CELDA) as u16;
            let fondo_en = |dx: usize| -> Rgb {
                let (bx, by) = ((px - lienzo.x) as usize + dx, (py - lienzo.y) as usize);
                if bx < lw && by < lh {
                    bg[by * lw + bx]
                } else {
                    FONDO
                }
            };
            let local = fondo_en(ANCHO_CELDA / 2);
            let fase = (i as f32 * 2.399).sin() * 3.0;
            let respira = 0.9 + 0.1 * (reloj * 1.3 + fase).sin();
            let (texto, rgb, negrita) = if let Some(c) = m.celdas[i] {
                let p = c.palabra as usize;
                let edad = c.edad.min(40) as f32;
                // Recién nacida: casi blanca y apareciendo desde el fondo.
                // Después toma su color y, con los años, se va apagando.
                let base = paleta(lex.tono[p]);
                let (rgb, alfa) = if c.edad == 0 {
                    (mezcla(base, (255.0, 250.0, 240.0), 1.0 - aparecer * 0.45), aparecer)
                } else {
                    (apagar(base, 1.0 - edad * 0.014, (1.0 - edad * 0.011) * respira, local), 1.0)
                };
                let resaltada = m.resaltadas.contains(&i);
                let rgb = if resaltada { mezcla(rgb, ORO, 0.55) } else { rgb };
                (centrar(&lex.palabras[p], ANCHO_CELDA), mezcla(local, rgb, alfa * vivo), c.edad == 0 || resaltada)
            } else if let Some(p) = m.fantasmas[i] {
                // La que acaba de morir se desvanece.
                let rgb = apagar(paleta(lex.tono[p as usize]), 0.3, 0.6, local);
                (centrar(&lex.palabras[p as usize], ANCHO_CELDA), mezcla(local, rgb, (1.0 - aparecer) * 0.8 * vivo), false)
            } else if (fase * 917.0).sin().abs() < 0.05 {
                // Polvo: puntos casi invisibles que titilan en el vacío.
                let brillo = 0.16 + 0.12 * (reloj * 0.6 + fase * 5.0).sin();
                (centrar("·", ANCHO_CELDA), mezcla(local, (150.0, 160.0, 200.0), brillo * vivo), false)
            } else {
                continue;
            };
            for (k, ch) in texto.chars().enumerate() {
                if ch == ' ' {
                    continue;
                }
                if let Some(cell) = buf.cell_mut((px + k as u16, py)) {
                    cell.set_char(ch);
                    cell.set_fg(color(rgb));
                    if negrita {
                        cell.set_style(Style::new().add_modifier(Modifier::BOLD));
                    }
                }
            }
        }
    }
    bg
}

/// Escribe `texto` centrado en la fila `y` de `area`, sin tocar el fondo.
fn centrado(buf: &mut Buffer, area: Rect, y: u16, spans: Vec<Span<'_>>) {
    let line = Line::from(spans);
    let w = (line.width() as u16).min(area.width);
    let x = area.x + (area.width - w) / 2;
    buf.set_line(x, y, &line, w);
}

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
/// tablero se apaga y el verso se escribe en el centro; luego todo vuelve.
fn dibujar_galeria(f: &mut Frame, m: &Mundo, lex: &Lexico, vista: &Vista, t: f32, reloj: f32) {
    let area = f.area();
    let ancho_tab = (m.ancho * ANCHO_CELDA) as u16;
    let ox = area.x + area.width.saturating_sub(ancho_tab) / 2;
    let oy = area.y + 1;
    let fase = vista.verso.as_ref().and_then(|(o, v, c)| escena(v, c.elapsed().as_secs_f32()).map(|e| (o, v, e)));
    let atenuar = fase.map_or(0.0, |(_, _, (a, _, _))| a);
    let buf = f.buffer_mut();
    pintar_tablero(buf, area, (ox, oy), m, lex, t, reloj, atenuar);

    // El verso, sobre una franja oscura que se funde con el fondo.
    if let Some((origen, verso, (a, visibles, opacidad))) = fase {
        let lineas = partir(verso, (area.width as usize).saturating_sub(16).clamp(20, 72));
        let medio = area.y + area.height / 2;
        let alto = lineas.len() as u16 + 3;
        let arriba = medio.saturating_sub(alto / 2 + 1);
        for py in area.y..area.y + area.height {
            let d = (py as f32 - (arriba as f32 + alto as f32 / 2.0)) / (alto as f32 * 0.5 + 2.0);
            let k = a * 0.9 * (-(d * d) * 1.4).exp();
            for px in area.x..area.x + area.width {
                if let Some(cell) = buf.cell_mut((px, py)) {
                    if let Color::Rgb(r, g, b) = cell.bg {
                        cell.set_bg(color(mezcla((r as f32, g as f32, b as f32), (2.0, 2.0, 5.0), k)));
                    }
                    if let Color::Rgb(r, g, b) = cell.fg {
                        cell.set_fg(color(mezcla((r as f32, g as f32, b as f32), (2.0, 2.0, 5.0), k * 0.9)));
                    }
                }
            }
        }
        // Bajo el texto, nada del tablero: ni letras ni negritas.
        let ancho_texto = lineas.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16 + 12;
        let x0 = area.x + area.width.saturating_sub(ancho_texto) / 2;
        for py in arriba.saturating_sub(1)..arriba + alto {
            for px in x0..(x0 + ancho_texto).min(area.x + area.width) {
                if let Some(cell) = buf.cell_mut((px, py)) {
                    let bg = cell.bg;
                    cell.reset();
                    cell.set_bg(bg);
                }
            }
        }
        let gris = color(mezcla((8.0, 8.0, 14.0), (128.0, 138.0, 160.0), opacidad));
        let palabras = origen.split_whitespace().collect::<Vec<_>>().join("   ·   ");
        centrado(buf, area, arriba, vec![Span::styled(palabras, Style::new().fg(gris))]);
        let claro = color(mezcla((8.0, 8.0, 14.0), (252.0, 248.0, 238.0), opacidad));
        let total: usize = verso.chars().count();
        let mut antes = 0;
        for (j, l) in lineas.iter().enumerate() {
            let n = l.chars().count();
            let mostradas = visibles.saturating_sub(antes).min(n);
            // El cursor va en la línea que se está escribiendo.
            let aqui = visibles < total && visibles >= antes && (visibles < antes + n + 1 || j + 1 == lineas.len());
            antes += n + 1;
            // Se centra la línea entera, no lo escrito, para que no baile mientras aparece.
            let mostrado: String = l.chars().take(mostradas).collect();
            centrado(
                buf,
                area,
                arriba + 2 + j as u16,
                vec![
                    Span::raw(" "),
                    Span::styled(mostrado, Style::new().fg(claro).add_modifier(Modifier::ITALIC)),
                    Span::styled(if aqui { "▌" } else { " " }, Style::new().fg(color(ORO))),
                    Span::raw(" ".repeat(n - mostradas)),
                ],
            );
        }
    }

    // Abajo: lo que dice el tablero, la firma y, un momento, los avisos.
    let abajo = area.y + area.height.saturating_sub(2);
    let tenue = Style::new().fg(Color::Rgb(84, 92, 112));
    if fase.is_none() {
        if let Some(fr) = m.frases.front() {
            let mut spans = vec![Span::styled(fr.texto.split_whitespace().collect::<Vec<_>>().join("  ·  "), tenue)];
            if vista.encargada == Some(fr.paso) {
                spans.push(Span::styled("  …", Style::new().fg(Color::Rgb(150, 124, 70))));
            }
            centrado(buf, area, abajo, spans);
        }
    }
    let firma = Line::from(Span::styled("verbia", Style::new().fg(Color::Rgb(92, 78, 46))));
    buf.set_line(area.x + area.width.saturating_sub(9), abajo, &firma, 7);
    if let Some(aviso) = &vista.aviso {
        let s = vista.aviso_desde.elapsed().as_secs_f32();
        let o = 1.0 - suave((s - 2.5) / 1.5);
        if o > 0.0 {
            let c = color(mezcla((10.0, 10.0, 16.0), ORO, o * 0.85));
            buf.set_line(area.x + 2, abajo, &Line::from(Span::styled(aviso.clone(), Style::new().fg(c))), area.width / 2);
        }
    }
}

fn dibujar_panel(f: &mut Frame, m: &Mundo, lex: &Lexico, vista: &Vista, t: f32, reloj: f32) {
    let [izq, panel] = Layout::horizontal([Constraint::Min(30), Constraint::Length(ANCHO_PANEL)]).areas(f.area());
    let [tab, verso] = Layout::vertical([Constraint::Min(8), Constraint::Length(ALTO_VERSO)]).areas(izq);

    // ── El tablero ──────────────────────────────────────────────────────────
    let titulo = Line::from(vec![
        Span::styled(" verbia ", Style::new().fg(color(ORO)).add_modifier(Modifier::BOLD)),
        Span::styled(vista.t.subtitulo, Style::new().fg(Color::Rgb(110, 124, 142))),
    ]);
    let marco = bloque(Some(titulo));
    let dentro = marco.inner(tab);
    f.render_widget(marco, tab);
    let ancho_tab = (m.ancho * ANCHO_CELDA) as u16;
    let ox = dentro.x + dentro.width.saturating_sub(ancho_tab) / 2;
    pintar_tablero(f.buffer_mut(), dentro, (ox, dentro.y), m, lex, t, reloj, 0.0);

    // ── El verso ────────────────────────────────────────────────────────────
    let gris = Style::new().fg(Color::Rgb(110, 124, 142));
    let mut v_lineas: Vec<Line> = vec![Line::from("")];
    match &vista.verso {
        Some((origen, texto, cuando)) => {
            let visibles = (cuando.elapsed().as_secs_f32() * 32.0) as usize;
            let mostrado: String = texto.chars().take(visibles).collect();
            let cursor = if visibles < texto.chars().count() { "▌" } else { "" };
            v_lineas.push(Line::from(Span::styled(origen.split_whitespace().collect::<Vec<_>>().join("  ·  "), gris)));
            v_lineas.push(Line::from(""));
            v_lineas.push(Line::from(vec![
                Span::styled(mostrado, Style::new().fg(Color::Rgb(250, 246, 236)).add_modifier(Modifier::ITALIC)),
                Span::styled(cursor, Style::new().fg(color(ORO))),
            ]));
        }
        None => {
            let txt = match m.frases.front() {
                Some(fr) => fr.texto.split_whitespace().collect::<Vec<_>>().join("  ·  "),
                None => "…".into(),
            };
            v_lineas.push(Line::from(Span::styled(txt, gris)));
            v_lineas.push(Line::from(""));
            v_lineas.push(Line::from(Span::styled(vista.t.esperando_poeta, Style::new().fg(Color::Rgb(60, 66, 80)))));
        }
    }
    f.render_widget(Paragraph::new(v_lineas).alignment(Alignment::Center).block(bloque(None)), verso);

    // ── El panel ────────────────────────────────────────────────────────────
    let blanco = Style::new().fg(Color::Rgb(230, 233, 238));
    let oro = Style::new().fg(color(ORO));
    let apagado = Style::new().fg(Color::Rgb(100, 110, 124));
    let dato = |k: &str, v: String| Line::from(vec![Span::styled(format!("{k:<13}"), gris), Span::styled(v, blanco)]);
    let mut p: Vec<Line> = vec![
        dato(vista.t.paso, m.paso.to_string()),
        dato(vista.t.poblacion, m.poblacion().to_string()),
        dato(vista.t.nacen_mueren, format!("+{} / -{}", m.nacimientos, m.muertes)),
        dato(vista.t.temperatura, format!("{:.1}", m.temperatura)),
        dato(
            vista.t.ritmo,
            if vista.pausa { vista.t.en_pausa.into() } else { format!("{:.1} {}", vista.ms as f32 / 1000.0, vista.t.s_por_paso) },
        ),
        dato(vista.t.poeta, vista.poeta.clone()),
        Line::from(""),
        Line::from(Span::styled(vista.t.tablero_dice, oro.add_modifier(Modifier::BOLD))),
        Line::from(""),
    ];
    let ancho_texto = ANCHO_PANEL.saturating_sub(10) as usize;
    let limite = panel.height.saturating_sub(12) as usize;
    let cursiva = Style::new().fg(Color::Rgb(236, 232, 222)).add_modifier(Modifier::ITALIC);
    for fr in m.frases.iter() {
        let mut b: Vec<Line> = Vec::new();
        for (j, l) in partir(&fr.texto, ancho_texto).into_iter().enumerate() {
            let num = if j == 0 { format!("{:>4}  ", fr.paso) } else { "      ".to_string() };
            b.push(Line::from(vec![Span::styled(num, apagado), Span::styled(l, apagado)]));
        }
        if let Some(v) = &fr.verso {
            for l in partir(v, ancho_texto) {
                b.push(Line::from(vec![Span::raw("      "), Span::styled(l, cursiva)]));
            }
        } else if vista.encargada == Some(fr.paso) {
            b.push(Line::from(vec![Span::raw("      "), Span::styled(vista.t.poeta_escribe, oro)]));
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
        p.push(Line::from(vec![Span::styled(format!("{k:>8}  "), blanco), Span::styled(d, gris)]));
    }
    f.render_widget(Paragraph::new(p).block(bloque(None).padding(Padding::new(1, 1, 0, 0))), panel);
}
