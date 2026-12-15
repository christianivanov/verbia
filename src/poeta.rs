//! El poeta: un modelo de lenguaje local que convierte la cadena de palabras
//! que suelta el tablero en un verso. Habla con cualquier servidor compatible
//! con la API de OpenAI (`/v1/chat/completions`): Ollama, llama.cpp server,
//! LM Studio…
//!
//! Corre en un hilo aparte para que la animación nunca espere al modelo.

use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread;
use std::time::Duration;

use crate::idioma::Textos;

pub struct Pedido {
    id: u64,
    pub palabras: String,
}

pub enum Respuesta {
    Verso { id: u64, texto: String },
    Fallo { motivo: String },
}

pub struct Poeta {
    pub modelo: String,
    pub ocupado: bool,
    pub ultimo_fallo: Option<String>,
    tx: Sender<Pedido>,
    rx: Receiver<Respuesta>,
}

impl Poeta {
    pub fn nuevo(url: &str, modelo: &str, t: &'static Textos) -> Self {
        let (tx_pedido, rx_pedido) = mpsc::channel::<Pedido>();
        let (tx_resp, rx_resp) = mpsc::channel::<Respuesta>();
        let url = format!("{}/chat/completions", url.trim_end_matches('/'));
        let modelo_hilo = modelo.to_string();
        thread::spawn(move || {
            let agente = ureq::AgentBuilder::new()
                .timeout_connect(Duration::from_secs(3))
                .timeout(Duration::from_secs(90))
                .build();
            for p in rx_pedido {
                let r = match versificar(&agente, &url, &modelo_hilo, t, &p.palabras) {
                    Ok(texto) => Respuesta::Verso { id: p.id, texto },
                    Err(motivo) => Respuesta::Fallo { motivo },
                };
                if tx_resp.send(r).is_err() {
                    break;
                }
            }
        });
        Poeta {
            modelo: modelo.to_string(),
            ocupado: false,
            ultimo_fallo: None,
            tx: tx_pedido,
            rx: rx_resp,
        }
    }

    /// Encarga un verso. Si el poeta está ocupado, no hace nada: el tablero
    /// va más rápido que el modelo y nos quedamos con la frase más reciente.
    pub fn encargar(&mut self, id: u64, palabras: &str) -> bool {
        if self.ocupado {
            return false;
        }
        if self
            .tx
            .send(Pedido {
                id,
                palabras: palabras.to_string(),
            })
            .is_ok()
        {
            self.ocupado = true;
            return true;
        }
        false
    }

    pub fn recoger(&mut self) -> Option<Respuesta> {
        match self.rx.try_recv() {
            Ok(r) => {
                self.ocupado = false;
                match &r {
                    Respuesta::Fallo { motivo, .. } => self.ultimo_fallo = Some(motivo.clone()),
                    Respuesta::Verso { .. } => self.ultimo_fallo = None,
                }
                Some(r)
            }
            Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => None,
        }
    }

    /// Versión síncrona, para el modo sin pantalla.
    pub fn esperar(&mut self) -> Option<Respuesta> {
        let r = self.rx.recv().ok();
        self.ocupado = false;
        r
    }
}

fn versificar(
    agente: &ureq::Agent,
    url: &str,
    modelo: &str,
    t: &Textos,
    palabras: &str,
) -> Result<String, String> {
    let cuerpo = serde_json::json!({
        "model": modelo,
        "temperature": 0.8,
        "max_tokens": 60,
        "stream": false,
        "messages": [
            {"role": "system", "content": t.instrucciones},
            {"role": "user", "content": format!("{}: {palabras}", t.palabras)}
        ]
    });
    let resp = agente.post(url).send_json(cuerpo).map_err(|e| match e {
        ureq::Error::Status(c, r) => format!(
            "el servidor respondió {c}: {}",
            r.into_string().unwrap_or_default()
        ),
        ureq::Error::Transport(t) => format!("no hay poeta en {url} ({t})"),
    })?;
    let v: serde_json::Value = resp
        .into_json()
        .map_err(|e| format!("respuesta rara: {e}"))?;
    let texto = v["choices"][0]["message"]["content"]
        .as_str()
        .ok_or("respuesta sin verso")?;
    Ok(limpiar(texto))
}

/// Primera línea con contenido, sin comillas ni adornos.
fn limpiar(t: &str) -> String {
    let linea = t
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    linea
        .trim_matches(|c: char| {
            c == '"' || c == '«' || c == '»' || c == '“' || c == '”' || c == '*' || c == '\''
        })
        .trim()
        .to_string()
}

/// Cuántas de las palabras del tablero aparecen en el verso (comparando raíces,
/// para perdonar conjugaciones y plurales). Sirve para descartar versos que se
/// inventan su propio poema.
pub fn fidelidad(palabras: &str, verso: &str) -> (usize, usize) {
    let verso = verso.to_lowercase();
    let total = palabras.split_whitespace().count();
    let usadas = palabras
        .split_whitespace()
        .filter(|w| {
            let n = w.chars().count();
            let raiz: String = w
                .chars()
                .take(n.saturating_sub(2).max(3).min(5).min(n))
                .collect();
            verso.contains(&raiz)
        })
        .count();
    (usadas, total)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn limpia_comillas_y_lineas() {
        assert_eq!(
            limpiar("\n«Bebe la lluvia con cuchara»\nexplicación"),
            "Bebe la lluvia con cuchara"
        );
    }

    #[test]
    fn fidelidad_perdona_conjugaciones() {
        let (u, t) = fidelidad("llorar boca vacío", "lloran las bocas vacías");
        assert_eq!((u, t), (3, 3));
        let (u, _) = fidelidad("rojo frío viento", "el mar azul");
        assert_eq!(u, 0);
    }
}
