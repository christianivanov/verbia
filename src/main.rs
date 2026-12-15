mod idioma;
mod lexico;
mod poeta;
mod ui;
mod vida;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use std::io::Write;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Opciones {
    sin_pantalla: bool,
    pasos: u64,
    ancho: usize,
    alto: usize,
    semilla: u64,
    temperatura: f32,
    poeta: bool,
    url: String,
    modelo: String,
    versos: usize,
    idioma: idioma::Idioma,
    galeria: bool,
    papel: bool,
}

const AYUDA: &str = "verbia: the game of life with words

  verbia                         run the animation in the terminal
  verbia --lang es               Spanish words, poet and interface (default: en)
  verbia --panel                 with side panel: numbers, phrases, keys (key z)
  verbia --theme paper           ink on paper instead of night (key c)
  verbia --seed 42               same seed, same world
  verbia --temperature 0.9       more chance in each birth (0.0-1.0)

The poet (a local model that turns the phrases into lines of verse):
  verbia --model qwen2.5:3b      model to use (default: qwen2.5:1.5b)
  verbia --poet URL              OpenAI-compatible server
                                 (default: http://localhost:11434/v1, Ollama)
  verbia --no-poet               just the board

Headless (prints the steps as text):
  verbia --headless --steps 60 --width 12 --height 14 --lines 5

Every option also has its Spanish name: --idioma, --semilla, --temperatura,
--modelo, --poeta, --sin-poeta, --tema, --sin-pantalla, --pasos, --ancho, --alto, --versos.";

fn leer_opciones() -> Opciones {
    let mut o = Opciones {
        sin_pantalla: false,
        pasos: 30,
        ancho: 12,
        alto: 14,
        semilla: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64,
        temperatura: 0.5,
        poeta: true,
        url: "http://localhost:11434/v1".into(),
        modelo: "qwen2.5:1.5b".into(),
        versos: 5,
        idioma: idioma::Idioma::En,
        galeria: true,
        papel: false,
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let val = |i: usize| args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--headless" | "--sin-pantalla" => o.sin_pantalla = true,
            "--no-poet" | "--sin-poeta" => o.poeta = false,
            "--gallery" | "--galeria" | "--galería" => o.galeria = true,
            "--panel" => o.galeria = false,
            "--theme" | "--tema" => {
                match val(i).as_str() {
                    "paper" | "papel" => o.papel = true,
                    "night" | "noche" => o.papel = false,
                    otro => eprintln!("unknown theme: {otro} (night, paper)"),
                }
                i += 1
            }
            "--steps" | "--pasos" => {
                o.pasos = val(i).parse().unwrap_or(o.pasos);
                i += 1
            }
            "--width" | "--ancho" => {
                o.ancho = val(i).parse().unwrap_or(o.ancho);
                i += 1
            }
            "--height" | "--alto" => {
                o.alto = val(i).parse().unwrap_or(o.alto);
                i += 1
            }
            "--seed" | "--semilla" => {
                o.semilla = val(i).parse().unwrap_or(o.semilla);
                i += 1
            }
            "--temperature" | "--temperatura" => {
                o.temperatura = val(i).parse().unwrap_or(o.temperatura);
                i += 1
            }
            "--poet" | "--poeta" => {
                o.url = val(i);
                i += 1
            }
            "--model" | "--modelo" => {
                o.modelo = val(i);
                i += 1
            }
            "--lines" | "--versos" => {
                o.versos = val(i).parse().unwrap_or(o.versos);
                i += 1
            }
            "--lang" | "--idioma" => {
                match idioma::Idioma::desde(&val(i)) {
                    Some(l) => o.idioma = l,
                    None => eprintln!("unknown language: {} (en, es)", val(i)),
                }
                i += 1
            }
            "-h" | "--help" => {
                println!("{AYUDA}");
                std::process::exit(0);
            }
            otro => eprintln!("unknown option: {otro} (try --help)"),
        }
        i += 1;
    }
    o
}

/// Guarda el verso en su frase si de verdad usa las palabras del tablero.
fn colocar_verso(m: &mut vida::Mundo, id: u64, texto: String) -> bool {
    if let Some(fr) = m.frases.iter_mut().find(|f| f.paso == id) {
        let (usadas, total) = poeta::fidelidad(&fr.texto, &texto);
        if !texto.is_empty() && usadas + 1 >= total {
            fr.verso = Some(texto);
            return true;
        }
    }
    false
}

fn sin_pantalla(o: &Opciones, lex: &lexico::Lexico) {
    let t = o.idioma.textos();
    let mut m = vida::Mundo::nuevo(o.ancho, o.alto, o.semilla, o.temperatura, lex);
    for _ in 0..=o.pasos {
        println!(
            "── {} {}  {} {}  +{} -{}",
            t.paso,
            m.paso,
            t.poblacion,
            m.poblacion(),
            m.nacimientos,
            m.muertes
        );
        for y in 0..m.alto {
            let fila: String = (0..m.ancho)
                .map(|x| match m.celdas[y * m.ancho + x] {
                    Some(c) => {
                        let w: String = lex.palabras[c.palabra as usize].chars().take(8).collect();
                        format!("{:<9}", if c.edad == 0 { w.to_uppercase() } else { w })
                    }
                    None => format!("{:<9}", "·"),
                })
                .collect();
            println!("{}", fila.trim_end());
        }
        m.avanzar(lex);
    }
    if o.poeta && o.versos > 0 {
        let mut p = poeta::Poeta::nuevo(&o.url, &o.modelo, t);
        let encargos: Vec<(u64, String)> = m
            .frases
            .iter()
            .take(o.versos)
            .map(|f| (f.paso, f.texto.clone()))
            .collect();
        for (id, texto) in encargos {
            p.encargar(id, &texto);
            match p.esperar() {
                Some(poeta::Respuesta::Verso { id, texto }) => {
                    if !colocar_verso(&mut m, id, texto.clone()) {
                        eprintln!("({}: {texto})", t.verso_descartado);
                    }
                }
                Some(poeta::Respuesta::Fallo { motivo }) => {
                    eprintln!("{}: {motivo}", t.poeta);
                    break;
                }
                None => break,
            }
        }
    }
    println!("\n{}:", t.tablero_dice);
    for f in m.frases.iter().rev() {
        println!("{:>4}  {}", f.paso, f.texto);
        if let Some(v) = &f.verso {
            println!("      → {v}");
        }
    }
}

fn guardar(m: &vida::Mundo, semilla: u64, t: &idioma::Textos) -> std::io::Result<String> {
    let ruta = t.archivo;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(ruta)?;
    writeln!(
        f,
        "# {} {semilla}, {} {}",
        t.semilla, t.hasta_el_paso, m.paso
    )?;
    for fr in m.frases.iter().rev() {
        writeln!(f, "{:>4}  {}", fr.paso, fr.texto)?;
        if let Some(v) = &fr.verso {
            writeln!(f, "      {v}")?;
        }
    }
    writeln!(f)?;
    Ok(ruta.to_string())
}

fn main() -> std::io::Result<()> {
    let o = leer_opciones();
    let lex = lexico::Lexico::cargar(o.idioma);
    let t = o.idioma.textos();
    if o.sin_pantalla {
        sin_pantalla(&o, &lex);
        return Ok(());
    }

    let mut poeta = poeta::Poeta::nuevo(&o.url, &o.modelo, t);
    let mut poeta_activo = o.poeta;
    // Si el servidor falla, esperamos un rato antes de volver a llamar.
    let mut reintento = Instant::now();

    let mut term = ratatui::init();
    let (w, h) = ui::tamano_tablero(term.get_frame().area(), o.galeria);
    let mut semilla = o.semilla;
    let mut m = vida::Mundo::nuevo(w, h, semilla, o.temperatura, &lex);
    let mut vista = ui::Vista {
        t,
        tema: if o.papel { &ui::PAPEL } else { &ui::NOCHE },
        galeria: o.galeria,
        pausa: false,
        ms: 1400,
        aviso: Some(format!("{} {semilla}", t.semilla)),
        aviso_desde: Instant::now(),
        verso_en_cola: None,
        poeta: String::new(),
        encargada: None,
        verso: None,
    };
    let arranque = Instant::now();
    let mut ultimo = Instant::now();
    let resultado = loop {
        // El poeta: recoger lo que haya escrito y, si está libre, darle la frase más nueva.
        if let Some(r) = poeta.recoger() {
            match r {
                poeta::Respuesta::Verso { id, texto } => {
                    if colocar_verso(&mut m, id, texto.clone()) {
                        let origen = m
                            .frases
                            .iter()
                            .find(|f| f.paso == id)
                            .map(|f| f.texto.clone())
                            .unwrap_or_default();
                        vista.recibir_verso(origen, texto);
                    }
                }
                poeta::Respuesta::Fallo { .. } => {
                    reintento = Instant::now() + Duration::from_secs(15)
                }
            }
            vista.encargada = None;
        }
        if poeta_activo && !poeta.ocupado && Instant::now() >= reintento {
            if let Some(fr) = m.frases.front().filter(|f| f.verso.is_none()) {
                if poeta.encargar(fr.paso, &fr.texto) {
                    vista.encargada = Some(fr.paso);
                }
            }
        }
        vista.poeta = if !poeta_activo {
            t.apagado.into()
        } else if poeta.ocupado {
            format!("{} · {}", poeta.modelo, t.escribiendo)
        } else if poeta.ultimo_fallo.is_some() {
            t.sin_conexion.into()
        } else {
            format!("{} · {}", poeta.modelo, t.esperando)
        };

        vista.al_dia();
        let avance = if vista.pausa {
            1.0
        } else {
            ultimo.elapsed().as_secs_f32() * 1000.0 / vista.ms as f32
        };
        let reloj = arranque.elapsed().as_secs_f32();
        if let Err(e) = term.draw(|f| ui::dibujar(f, &m, &lex, &vista, avance, reloj)) {
            break Err(e);
        }
        // Dibujamos a ~30 fps para que las palabras aparezcan y se apaguen suavemente.
        let espera = Duration::from_millis(33);
        if event::poll(espera)? {
            let ev = event::read()?;
            if let Event::Resize(..) = ev {
                let (w, h) = ui::tamano_tablero(term.get_frame().area(), vista.galeria);
                m.redimensionar(w, h);
            }
            if let Event::Key(k) = ev {
                if k.kind != KeyEventKind::Press {
                    continue;
                }
                match k.code {
                    KeyCode::Char('q') | KeyCode::Esc => break Ok(()),
                    KeyCode::Char(' ') => vista.pausa = !vista.pausa,
                    KeyCode::Char('+') => vista.ms = (vista.ms * 3 / 4).max(150),
                    KeyCode::Char('-') => vista.ms = (vista.ms * 4 / 3).min(6000),
                    KeyCode::Char('s') => m.rafaga(&lex),
                    KeyCode::Char('c') => {
                        vista.tema = ui::otro_tema(vista.tema);
                        let nombre = if ui::es_papel(vista.tema) {
                            t.tema_papel
                        } else {
                            t.tema_noche
                        };
                        vista.avisar(format!("{} {nombre}", t.tema));
                    }
                    KeyCode::Char('z') => {
                        vista.galeria = !vista.galeria;
                        let (w, h) = ui::tamano_tablero(term.get_frame().area(), vista.galeria);
                        m.redimensionar(w, h);
                    }
                    KeyCode::Char('p') => {
                        poeta_activo = !poeta_activo;
                        reintento = Instant::now();
                    }
                    KeyCode::Char('t') => {
                        m.temperatura = match m.temperatura {
                            t if t < 0.35 => 0.5,
                            t if t < 0.75 => 0.9,
                            _ => 0.2,
                        };
                        vista.avisar(format!("{} {:.1}", t.temperatura, m.temperatura));
                    }
                    KeyCode::Char('g') => vista.avisar(match guardar(&m, semilla, t) {
                        Ok(r) => format!("{} {r}", t.guardado_en),
                        Err(e) => format!("{}: {e}", t.no_se_pudo_guardar),
                    }),
                    KeyCode::Char('r') => {
                        semilla = fastrand::u64(..);
                        let (w, h) = ui::tamano_tablero(term.get_frame().area(), vista.galeria);
                        m = vida::Mundo::nuevo(w, h, semilla, m.temperatura, &lex);
                        vista.avisar(format!("{} {semilla}", t.semilla));
                    }
                    _ => {}
                }
            }
        }
        if ultimo.elapsed() >= Duration::from_millis(vista.ms) {
            ultimo = Instant::now();
            if !vista.pausa {
                m.avanzar(&lex);
            }
        }
    };
    ratatui::restore();
    resultado
}
