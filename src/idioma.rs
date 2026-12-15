//! Languages: the lexicon and every text verbia shows or sends to the poet.
//! English is the default; `--lang es` switches everything to Spanish.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Idioma {
    En,
    Es,
}

impl Idioma {
    pub fn desde(codigo: &str) -> Option<Self> {
        match codigo.to_lowercase().as_str() {
            "en" | "english" | "inglés" | "ingles" => Some(Idioma::En),
            "es" | "spanish" | "español" | "espanol" => Some(Idioma::Es),
            _ => None,
        }
    }

    pub fn textos(self) -> &'static Textos {
        match self {
            Idioma::En => &EN,
            Idioma::Es => &ES,
        }
    }
}

pub struct Textos {
    pub subtitulo: &'static str,
    pub esperando_poeta: &'static str,
    pub poeta_escribe: &'static str,
    pub tablero_dice: &'static str,
    pub paso: &'static str,
    pub poblacion: &'static str,
    pub nacen_mueren: &'static str,
    pub temperatura: &'static str,
    pub ritmo: &'static str,
    pub en_pausa: &'static str,
    pub s_por_paso: &'static str,
    pub poeta: &'static str,
    pub teclas: [(&'static str, &'static str); 10],
    pub tema: &'static str,
    pub tema_noche: &'static str,
    pub tema_papel: &'static str,
    pub apagado: &'static str,
    pub escribiendo: &'static str,
    pub esperando: &'static str,
    pub sin_conexion: &'static str,
    pub semilla: &'static str,
    pub guardado_en: &'static str,
    pub no_se_pudo_guardar: &'static str,
    pub archivo: &'static str,
    pub hasta_el_paso: &'static str,
    pub verso_descartado: &'static str,
    /// What the poet is told to do.
    pub instrucciones: &'static str,
    /// Comes before the words in the request to the poet.
    pub palabras: &'static str,
}

pub static EN: Textos = Textos {
    subtitulo: "· the game of life with words ",
    esperando_poeta: "waiting for the poet",
    poeta_escribe: "the poet is writing…",
    tablero_dice: "THE BOARD SAYS",
    paso: "step",
    poblacion: "population",
    nacen_mueren: "born/died",
    temperatura: "temperature",
    ritmo: "pace",
    en_pausa: "paused",
    s_por_paso: "s per step",
    poeta: "poet",
    teclas: [
        ("space", "pause"),
        ("+ / -", "faster / slower"),
        ("t", "temperature"),
        ("s", "burst of words"),
        ("p", "poet on / off"),
        ("g", "save phrases and lines"),
        ("z", "gallery / panel"),
        ("c", "night / paper"),
        ("r", "new world"),
        ("q", "quit"),
    ],
    tema: "theme",
    tema_noche: "night",
    tema_papel: "paper",
    apagado: "off",
    escribiendo: "writing",
    esperando: "waiting",
    sin_conexion: "not connected (ollama serve?)",
    semilla: "seed",
    guardado_en: "saved to",
    no_se_pudo_guardar: "could not save",
    archivo: "verbia_phrases.txt",
    hasta_el_paso: "up to step",
    verso_descartado: "line discarded, it does not use the words",
    instrucciones: "You are a poet. I give you a few loose English words. \
Write ONE line of verse in English, 6 to 16 words long, that uses all of those words. \
You may add articles, prepositions, conjunctions and pronouns, conjugate the verbs and \
change singular or plural, but do not add new nouns, adjectives or verbs. \
Keep it gentle and suitable for all audiences. \
Reply with the line only: no quotes, no title and no explanation.",
    palabras: "Words",
};

pub static ES: Textos = Textos {
    subtitulo: "· el juego de la vida con palabras ",
    esperando_poeta: "esperando al poeta",
    poeta_escribe: "el poeta escribe…",
    tablero_dice: "EL TABLERO DICE",
    paso: "paso",
    poblacion: "población",
    nacen_mueren: "nacen/mueren",
    temperatura: "temperatura",
    ritmo: "ritmo",
    en_pausa: "en pausa",
    s_por_paso: "s por paso",
    poeta: "poeta",
    teclas: [
        ("espacio", "pausa"),
        ("+ / -", "más rápido / más lento"),
        ("t", "temperatura"),
        ("s", "ráfaga de palabras"),
        ("p", "encender / apagar poeta"),
        ("g", "guardar frases y versos"),
        ("z", "galería / panel"),
        ("c", "noche / papel"),
        ("r", "otro mundo"),
        ("q", "salir"),
    ],
    tema: "tema",
    tema_noche: "noche",
    tema_papel: "papel",
    apagado: "apagado",
    escribiendo: "escribiendo",
    esperando: "esperando",
    sin_conexion: "sin conexión (¿ollama serve?)",
    semilla: "semilla",
    guardado_en: "guardado en",
    no_se_pudo_guardar: "no se pudo guardar",
    archivo: "verbia_frases.txt",
    hasta_el_paso: "hasta el paso",
    verso_descartado: "verso descartado por no usar las palabras",
    instrucciones: "Eres un poeta. Te doy unas palabras sueltas en español. \
Escribe UN solo verso en español, de 6 a 16 palabras, que use todas esas palabras. \
Puedes añadir artículos, preposiciones y conjunciones, conjugar los verbos y cambiar \
el género o el número, pero no añadas sustantivos, adjetivos ni verbos nuevos. \
Que sea delicado y apto para todos los públicos. \
Responde solo con el verso: sin comillas, sin título y sin explicar nada.",
    palabras: "Palabras",
};
