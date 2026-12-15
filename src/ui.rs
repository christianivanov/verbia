use crate::idioma::Textos;
use crate::lexico::Lexico;
use crate::vida::Mundo;
use ratatui::{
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
    pub pausa: bool,
    pub ms: u64,
    pub aviso: Option<String>,
    /// Estado del poeta en una línea ("qwen2.5:1.5b · escribiendo").
    pub poeta: String,
    /// Paso de la frase que el poeta está versificando ahora mismo.
    pub encargada: Option<u64>,
    /// Último verso: (palabras del tablero, verso, cuándo llegó).
    pub verso: Option<(String, String, Instant)>,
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

/// Apaga un color hacia el gris y hacia el fondo: `sat` 1 lo deja igual, `luz` 1 también.
fn apagar(c: Rgb, sat: f32, luz: f32) -> Rgb {
    let gris = (c.0 + c.1 + c.2) / 3.0;
    let s = mezcla((gris, gris, gris), c, sat);
    mezcla(FONDO, s, luz)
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

pub fn tamano_tablero(area: Rect) -> (usize, usize) {
    let w = area.width.saturating_sub(ANCHO_PANEL + 4) as usize / ANCHO_CELDA;
    let h = area.height.saturating_sub(ALTO_VERSO + 4) as usize;
    (w.max(6), h.max(6))
}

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

/// `t`: cuánto llevamos de la transición entre el paso anterior y este (0..1).
/// `reloj`: segundos desde que arrancó, para la respiración de las palabras.
pub fn dibujar(f: &mut Frame, m: &Mundo, lex: &Lexico, vista: &Vista, t: f32, reloj: f32) {
    let [izq, panel] = Layout::horizontal([Constraint::Min(30), Constraint::Length(ANCHO_PANEL)]).areas(f.area());
    let [tab, verso] = Layout::vertical([Constraint::Min(8), Constraint::Length(ALTO_VERSO)]).areas(izq);

    // ── El tablero ──────────────────────────────────────────────────────────
    let aparecer = suave(t / 0.5);
    let mut lineas = Vec::with_capacity(m.alto);
    for y in 0..m.alto {
        let mut spans = Vec::with_capacity(m.ancho);
        for x in 0..m.ancho {
            let i = y * m.ancho + x;
            let fase = (i as f32 * 2.399).sin() * 3.0;
            let respira = 0.9 + 0.1 * (reloj * 1.3 + fase).sin();
            let span = if let Some(c) = m.celdas[i] {
                let p = c.palabra as usize;
                let tono = lex.tono[p];
                let edad = c.edad.min(40) as f32;
                // Recién nacida: casi blanca y apareciendo desde el fondo.
                // Después toma su color y, con los años, se va apagando.
                let base = paleta(tono);
                let (rgb, alfa) = if c.edad == 0 {
                    (mezcla(base, (255.0, 250.0, 240.0), 1.0 - aparecer * 0.45), aparecer)
                } else {
                    (apagar(base, 1.0 - edad * 0.014, (1.0 - edad * 0.011) * respira), 1.0)
                };
                let resaltada = m.resaltadas.contains(&i);
                let rgb = if resaltada { mezcla(rgb, ORO, 0.55) } else { rgb };
                let mut estilo = Style::new().fg(color(mezcla(FONDO, rgb, alfa)));
                if c.edad == 0 || resaltada {
                    estilo = estilo.add_modifier(Modifier::BOLD);
                }
                if resaltada {
                    estilo = estilo.bg(Color::Rgb(26, 23, 14));
                }
                Span::styled(centrar(&lex.palabras[p], ANCHO_CELDA), estilo)
            } else if let Some(p) = m.fantasmas[i] {
                // La que acaba de morir se desvanece.
                let rgb = apagar(paleta(lex.tono[p as usize]), 0.3, 0.6);
                let alfa = (1.0 - aparecer) * 0.8;
                Span::styled(centrar(&lex.palabras[p as usize], ANCHO_CELDA), Style::new().fg(color(mezcla(FONDO, rgb, alfa))))
            } else if (fase * 917.0).sin().abs() < 0.05 {
                // Polvo: puntos casi invisibles que titilan en el vacío.
                let brillo = 0.14 + 0.1 * (reloj * 0.6 + fase * 5.0).sin();
                let polvo = mezcla(FONDO, (150.0, 160.0, 200.0), brillo);
                Span::styled(centrar("·", ANCHO_CELDA), Style::new().fg(color(polvo)))
            } else {
                Span::raw(" ".repeat(ANCHO_CELDA))
            };
            spans.push(span);
        }
        lineas.push(Line::from(spans));
    }
    let titulo = Line::from(vec![
        Span::styled(" verbia ", Style::new().fg(color(ORO)).add_modifier(Modifier::BOLD)),
        Span::styled(vista.t.subtitulo, Style::new().fg(Color::Rgb(110, 124, 142))),
    ]);
    let ancho_tab = (m.ancho * ANCHO_CELDA) as u16 + 2;
    let relleno = tab.width.saturating_sub(ancho_tab) / 2;
    f.render_widget(
        Paragraph::new(lineas).block(bloque(Some(titulo)).padding(Padding::new(relleno, 0, 0, 0))),
        tab,
    );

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
