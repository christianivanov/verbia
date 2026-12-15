//! El léxico: palabras con sus vectores (los de los modelos `md` de spaCy),
//! ya centrados y normalizados, metidos dentro del binario. Uno por idioma.

use crate::idioma::Idioma;

const VECTORES_EN: &[u8] = include_bytes!("../data/en/vectors.bin");
const PALABRAS_EN: &str = include_str!("../data/en/words.txt");
const VECTORES_ES: &[u8] = include_bytes!("../data/es/vectors.bin");
const PALABRAS_ES: &str = include_str!("../data/es/words.txt");

pub struct Lexico {
    pub palabras: Vec<String>,
    pub dim: usize,
    datos: Vec<f32>,
    /// Tono (0..360) de cada palabra, sacado de sus dos componentes principales:
    /// palabras de significado parecido comparten color.
    pub tono: Vec<f32>,
}

pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub fn normalizar(v: &mut [f32]) {
    let n = dot(v, v).sqrt();
    if n > 1e-6 {
        v.iter_mut().for_each(|x| *x /= n);
    }
}

impl Lexico {
    pub fn cargar(idioma: Idioma) -> Self {
        let (vectores, texto) = match idioma {
            Idioma::En => (VECTORES_EN, PALABRAS_EN),
            Idioma::Es => (VECTORES_ES, PALABRAS_ES),
        };
        let n = u32::from_le_bytes(vectores[0..4].try_into().unwrap()) as usize;
        let dim = u32::from_le_bytes(vectores[4..8].try_into().unwrap()) as usize;
        let datos: Vec<f32> = vectores[8..]
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
            .collect();
        let palabras: Vec<String> = texto.lines().map(str::to_owned).collect();
        assert_eq!(palabras.len(), n, "palabras y vectores no cuadran");
        assert_eq!(datos.len(), n * dim);
        let mut lex = Lexico {
            palabras,
            dim,
            datos,
            tono: Vec::new(),
        };
        lex.tono = lex.calcular_tonos();
        lex
    }

    pub fn len(&self) -> usize {
        self.palabras.len()
    }

    pub fn v(&self, i: u16) -> &[f32] {
        let i = i as usize;
        &self.datos[i * self.dim..(i + 1) * self.dim]
    }

    /// Las k palabras más cercanas a `q`, sin contar las de `excluir`.
    pub fn cercanas(&self, q: &[f32], excluir: &[u16], k: usize) -> Vec<(u16, f32)> {
        let mut mejores: Vec<(u16, f32)> = Vec::with_capacity(k + 1);
        for i in 0..self.len() as u16 {
            if excluir.contains(&i) {
                continue;
            }
            let s = dot(q, self.v(i));
            if mejores.len() < k || s > mejores[mejores.len() - 1].1 {
                let pos = mejores
                    .iter()
                    .position(|&(_, t)| s > t)
                    .unwrap_or(mejores.len());
                mejores.insert(pos, (i, s));
                mejores.truncate(k);
            }
        }
        mejores
    }

    /// PCA de andar por casa (iteración de potencias) para colorear por significado.
    fn calcular_tonos(&self) -> Vec<f32> {
        let n = self.len();
        let d = self.dim;
        let mul = |x: &[f32]| -> Vec<f32> {
            // C·x = Xᵀ (X x)
            let xs: Vec<f32> = (0..n).map(|i| dot(self.v(i as u16), x)).collect();
            let mut out = vec![0.0; d];
            for i in 0..n {
                for (o, a) in out.iter_mut().zip(self.v(i as u16)) {
                    *o += a * xs[i];
                }
            }
            out
        };
        let mut c1: Vec<f32> = (0..d).map(|j| ((j * 7 + 3) % 11) as f32 - 5.0).collect();
        normalizar(&mut c1);
        for _ in 0..60 {
            c1 = mul(&c1);
            normalizar(&mut c1);
        }
        let mut c2: Vec<f32> = (0..d).map(|j| ((j * 5 + 1) % 13) as f32 - 6.0).collect();
        for _ in 0..60 {
            let p = dot(&c2, &c1);
            c2.iter_mut().zip(&c1).for_each(|(a, b)| *a -= p * b);
            normalizar(&mut c2);
            c2 = mul(&c2);
            normalizar(&mut c2);
        }
        (0..n)
            .map(|i| {
                let v = self.v(i as u16);
                let a = dot(v, &c2).atan2(dot(v, &c1));
                (a.to_degrees() + 360.0) % 360.0
            })
            .collect()
    }
}
