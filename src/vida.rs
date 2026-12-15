//! El autómata. Reglas de Conway con una capa de significado encima:
//!
//! - Una palabra SOBREVIVE si tiene 2 o 3 vecinas y no desentona con ellas
//!   (coseno con la media de sus vecinas por encima de un umbral). Con 4 vecinas
//!   también aguanta, pero solo si encaja muy bien.
//! - En una casilla vacía NACE una palabra si tiene 3 vecinas, o 2 que se
//!   parezcan mucho entre sí. La recién nacida es la mezcla de sus madres:
//!   la palabra del léxico más cercana a la suma de sus vectores (sin repetir
//!   ninguna de ellas), con un poco de azar controlado por la temperatura.
//! - Si la población cae mucho, llega una ráfaga de palabras nuevas.

use crate::lexico::{dot, normalizar, Lexico};
use std::collections::{HashSet, VecDeque};

#[derive(Clone, Copy)]
pub struct Celda {
    pub palabra: u16,
    pub edad: u16,
}

pub struct Frase {
    pub paso: u64,
    pub texto: String,
    /// El verso que escribió el poeta a partir de `texto`, si lo hay.
    pub verso: Option<String>,
}

pub struct Mundo {
    pub ancho: usize,
    pub alto: usize,
    pub celdas: Vec<Option<Celda>>,
    /// Palabras que acaban de morir: se ven un paso más, apagándose.
    pub fantasmas: Vec<Option<u16>>,
    pub paso: u64,
    pub temperatura: f32,
    pub nacimientos: usize,
    pub muertes: usize,
    pub frases: VecDeque<Frase>,
    /// Casillas de la última frase leída, para resaltarlas en el tablero.
    pub resaltadas: Vec<usize>,
    vistas: HashSet<Vec<u16>>,
    cuenta: Vec<u32>,
    rng: fastrand::Rng,
}

impl Mundo {
    pub fn nuevo(ancho: usize, alto: usize, semilla: u64, temperatura: f32, lex: &Lexico) -> Self {
        let mut m = Mundo {
            ancho,
            alto,
            celdas: vec![None; ancho * alto],
            fantasmas: vec![None; ancho * alto],
            paso: 0,
            temperatura,
            nacimientos: 0,
            muertes: 0,
            frases: VecDeque::new(),
            resaltadas: Vec::new(),
            vistas: HashSet::new(),
            cuenta: Vec::new(),
            rng: fastrand::Rng::with_seed(semilla),
        };
        m.sembrar(lex);
        m
    }

    /// Siembra inicial en "territorios": unos cuantos centros de significado,
    /// y cada casilla toma palabras del vecindario semántico de su centro más cercano.
    fn sembrar(&mut self, lex: &Lexico) {
        let n_terr = 5.max((self.ancho * self.alto) / 60).min(9);
        let centros: Vec<(f32, f32, Vec<u16>)> = (0..n_terr)
            .map(|_| {
                let semilla = self.rng.u16(0..lex.len() as u16);
                let familia = lex
                    .cercanas(lex.v(semilla), &[], 14)
                    .into_iter()
                    .map(|(i, _)| i)
                    .collect();
                (
                    self.rng.f32() * self.ancho as f32,
                    self.rng.f32() * self.alto as f32,
                    familia,
                )
            })
            .collect();
        for y in 0..self.alto {
            for x in 0..self.ancho {
                if self.rng.f32() > 0.38 {
                    continue;
                }
                let (_, _, fam) = centros
                    .iter()
                    .min_by(|a, b| {
                        let da = (a.0 - x as f32).powi(2) + (a.1 - y as f32).powi(2) * 4.0;
                        let db = (b.0 - x as f32).powi(2) + (b.1 - y as f32).powi(2) * 4.0;
                        da.partial_cmp(&db).unwrap()
                    })
                    .unwrap();
                let p = fam[self.rng.usize(0..fam.len())];
                self.celdas[y * self.ancho + x] = Some(Celda {
                    palabra: p,
                    edad: 3,
                });
            }
        }
    }

    /// Lanza una ráfaga de palabras de una misma familia en un punto al azar.
    pub fn rafaga(&mut self, lex: &Lexico) {
        let cx = self.rng.usize(0..self.ancho);
        let cy = self.rng.usize(0..self.alto);
        let semilla = self.rng.u16(0..lex.len() as u16);
        let fam: Vec<u16> = lex
            .cercanas(lex.v(semilla), &[], 10)
            .into_iter()
            .map(|(i, _)| i)
            .collect();
        for dy in 0..4 {
            for dx in 0..5 {
                if self.rng.f32() < 0.55 {
                    let x = (cx + dx) % self.ancho;
                    let y = (cy + dy) % self.alto;
                    let p = fam[self.rng.usize(0..fam.len())];
                    self.celdas[y * self.ancho + x] = Some(Celda {
                        palabra: p,
                        edad: 0,
                    });
                }
            }
        }
    }

    /// Cambia el tamaño del tablero conservando lo que quepa, centrado.
    pub fn redimensionar(&mut self, ancho: usize, alto: usize) {
        if ancho == self.ancho && alto == self.alto {
            return;
        }
        let dx = ancho as isize - self.ancho as isize;
        let dy = alto as isize - self.alto as isize;
        let mut celdas = vec![None; ancho * alto];
        for y in 0..self.alto {
            for x in 0..self.ancho {
                let (nx, ny) = (x as isize + dx / 2, y as isize + dy / 2);
                if nx >= 0 && ny >= 0 && (nx as usize) < ancho && (ny as usize) < alto {
                    celdas[ny as usize * ancho + nx as usize] = self.celdas[y * self.ancho + x];
                }
            }
        }
        self.celdas = celdas;
        self.fantasmas = vec![None; ancho * alto];
        self.resaltadas.clear();
        self.ancho = ancho;
        self.alto = alto;
    }

    pub fn poblacion(&self) -> usize {
        self.celdas.iter().filter(|c| c.is_some()).count()
    }

    fn vecinas(&self, x: usize, y: usize, out: &mut Vec<u16>) {
        out.clear();
        for dy in [self.alto - 1, 0, 1] {
            for dx in [self.ancho - 1, 0, 1] {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = (x + dx) % self.ancho;
                let ny = (y + dy) % self.alto;
                if let Some(c) = self.celdas[ny * self.ancho + nx] {
                    out.push(c.palabra);
                }
            }
        }
    }

    fn suma(lex: &Lexico, ps: &[u16]) -> Vec<f32> {
        let mut s = vec![0.0; lex.dim];
        for &p in ps {
            s.iter_mut().zip(lex.v(p)).for_each(|(a, b)| *a += b);
        }
        s
    }

    fn elegir_hija(&mut self, lex: &Lexico, madres: &[u16]) -> u16 {
        let mut q = Self::suma(lex, madres);
        normalizar(&mut q);
        // Mutación: un empujón aleatorio, mayor cuanto más temperatura.
        let ruido = 0.12 * self.temperatura;
        q.iter_mut()
            .for_each(|x| *x += (self.rng.f32() - 0.5) * ruido);
        normalizar(&mut q);
        // Lo que abunda, cansa: las palabras muy repetidas en el tablero pierden puntos.
        let pob = self.cuenta.iter().map(|&c| c as f32).sum::<f32>().max(1.0);
        let mut cand: Vec<(u16, f32)> = lex
            .cercanas(&q, madres, 12)
            .into_iter()
            .map(|(i, s)| (i, s - 4.0 * self.cuenta[i as usize] as f32 / pob))
            .collect();
        cand.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        cand.truncate(5);
        let t = self.temperatura.max(0.03) * 0.12;
        let pesos: Vec<f32> = cand
            .iter()
            .map(|&(_, s)| ((s - cand[0].1) / t).exp())
            .collect();
        let total: f32 = pesos.iter().sum();
        let mut r = self.rng.f32() * total;
        for (i, w) in pesos.iter().enumerate() {
            if r < *w {
                return cand[i].0;
            }
            r -= w;
        }
        cand[0].0
    }

    pub fn avanzar(&mut self, lex: &Lexico) {
        let mut nuevas = vec![None; self.celdas.len()];
        let mut fantasmas = vec![None; self.celdas.len()];
        let mut vec_buf = Vec::with_capacity(8);
        self.nacimientos = 0;
        self.muertes = 0;
        self.cuenta = vec![0; lex.len()];
        for c in self.celdas.iter().flatten() {
            self.cuenta[c.palabra as usize] += 1;
        }
        for y in 0..self.alto {
            for x in 0..self.ancho {
                let i = y * self.ancho + x;
                self.vecinas(x, y, &mut vec_buf);
                let n = vec_buf.len();
                match self.celdas[i] {
                    Some(c) => {
                        let encaje = if n == 0 {
                            -1.0
                        } else {
                            let mut m = Self::suma(lex, &vec_buf);
                            normalizar(&mut m);
                            dot(lex.v(c.palabra), &m)
                        };
                        // Encajar es necesario, pero repetirse aburre: lo que es casi igual
                        // que sus vecinas también muere. Y las palabras viejas se cansan.
                        let vive = (((n == 2 || n == 3) && encaje > 0.0)
                            || (n == 4 && encaje > 0.32))
                            && encaje < 0.62
                            && !(c.edad > 24 && self.rng.f32() < 0.05);
                        if vive {
                            nuevas[i] = Some(Celda {
                                palabra: c.palabra,
                                edad: c.edad.saturating_add(1),
                            });
                        } else {
                            fantasmas[i] = Some(c.palabra);
                            self.muertes += 1;
                        }
                    }
                    None => {
                        let afinidad = if n == 2 {
                            dot(lex.v(vec_buf[0]), lex.v(vec_buf[1]))
                        } else {
                            0.0
                        };
                        let afines = afinidad > 0.42 && afinidad < 0.6;
                        if n == 3 || afines {
                            let madres = vec_buf.clone();
                            let hija = self.elegir_hija(lex, &madres);
                            nuevas[i] = Some(Celda {
                                palabra: hija,
                                edad: 0,
                            });
                            self.nacimientos += 1;
                        }
                    }
                }
            }
        }
        self.celdas = nuevas;
        self.fantasmas = fantasmas;
        self.paso += 1;
        if self.poblacion() < (self.ancho * self.alto) / 12 || self.paso % 40 == 0 {
            self.rafaga(lex);
        }
        self.leer_frase(lex);
    }

    /// Busca en las filas tramos de 3+ palabras seguidas que contengan alguna
    /// recién nacida, y apunta el más coherente: es lo que "dice" el tablero.
    fn leer_frase(&mut self, lex: &Lexico) {
        let mut mejor: Option<(f32, Vec<u16>, usize)> = None;
        for y in 0..self.alto {
            let mut x = 0;
            while x < self.ancho {
                if self.celdas[y * self.ancho + x].is_none() {
                    x += 1;
                    continue;
                }
                let ini = x;
                while x < self.ancho && self.celdas[y * self.ancho + x].is_some() {
                    x += 1;
                }
                let tramo: Vec<Celda> = (ini..x)
                    .map(|k| self.celdas[y * self.ancho + k].unwrap())
                    .collect();
                if tramo.len() < 3 || !tramo.iter().any(|c| c.edad == 0) {
                    continue;
                }
                let tramo: Vec<u16> = tramo.iter().take(5).map(|c| c.palabra).collect();
                let mut distintas = tramo.clone();
                distintas.sort();
                distintas.dedup();
                if distintas.len() < tramo.len() {
                    continue;
                }
                let coh = tramo
                    .windows(2)
                    .map(|w| dot(lex.v(w[0]), lex.v(w[1])))
                    .sum::<f32>()
                    / (tramo.len() - 1) as f32;
                if coh < 0.1 || coh > 0.5 || self.vistas.contains(&distintas) {
                    continue;
                }
                // Ni sopa de palabras ni lista de sinónimos: buscamos el punto medio.
                let nota = -(coh - 0.28).abs() + 0.02 * tramo.len() as f32;
                if mejor.as_ref().map_or(true, |(s, _, _)| nota > *s) {
                    mejor = Some((nota, tramo, y * self.ancho + ini));
                }
            }
        }
        self.resaltadas.clear();
        if let Some((_, tramo, inicio)) = mejor {
            self.resaltadas = (inicio..inicio + tramo.len()).collect();
            let mut clave = tramo.clone();
            clave.sort();
            self.vistas.insert(clave);
            let texto = tramo
                .iter()
                .map(|&p| lex.palabras[p as usize].as_str())
                .collect::<Vec<_>>()
                .join(" ");
            if self.frases.front().map_or(true, |f| {
                !f.texto.contains(&texto) && !texto.contains(&f.texto)
            }) {
                self.frases.push_front(Frase {
                    paso: self.paso,
                    texto,
                    verso: None,
                });
                self.frases.truncate(40);
            }
        }
    }
}
