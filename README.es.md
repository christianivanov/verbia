<p align="center">
  <img src="assets/banner.svg" alt="verbia" width="100%">
</p>

<p align="center">
  <a href="README.md">English</a> · <b>Español</b>
</p>

<p align="center">
  <i>El juego de la vida de Conway, pero cada célula es una palabra.</i><br>
  Las palabras viven, se mezclan y mueren según cuántas vecinas tienen <b>y según lo que significan</b>.<br>
  Del tablero van saliendo frases que nadie ha escrito.
</p>

<p align="center">
  <img src="assets/screenshot-es.png" alt="verbia en modo galería, en español: el tablero de palabras sobre el cielo de noche y un verso en el centro" width="100%">
</p>

<p align="center">
  <sub>En movimiento (en inglés) en el <a href="README.md">README principal</a>.</sub>
</p>

<br>

## ✦ Ejecutar

```bash
cargo run --release -- --idioma es
```

Por defecto habla inglés; con `--idioma es` (o `--lang es`) todo pasa a español: las
palabras, el poeta y la interfaz.

Ocupa toda la terminal: cuanto más grande la ventana, más tablero. Mejor en una
terminal con color real (iTerm2, WezTerm, Alacritty, Kitty, la de VS Code/Cursor).

## ✦ El poeta

Las cadenas que suelta el tablero ("lluvia agua cuchara boca vacío") no tienen
gramática: el autómata sabe de significado, no de sintaxis. El poeta es un modelo
de lenguaje local que las convierte en un verso usando esas palabras y solo
añadiendo artículos, preposiciones y conjugaciones. Si el verso se inventa
palabras propias, se descarta.

Con [Ollama](https://ollama.com):

```bash
ollama pull qwen2.5:1.5b      # ~1 GB, va bien en CPU
cargo run --release -- --idioma es
```

`verbia` habla con cualquier servidor compatible con la API de OpenAI, así que
también vale llama.cpp (`llama-server`) o LM Studio:

```bash
verbia --idioma es --poeta http://localhost:8080/v1 --modelo lo-que-sea
verbia --idioma es --modelo qwen2.5:3b    # más calidad, más lento
verbia --idioma es --sin-poeta            # solo el tablero
```

Si no hay servidor, el tablero sigue funcionando y el panel lo indica.

| Tecla | Qué hace |
|---|---|
| `espacio` | pausa |
| `+` / `-` | más rápido / más lento (por defecto 1,4 s por paso) |
| `t` | temperatura: 0.2 → 0.5 → 0.9 (cuánto azar hay al nacer) |
| `s` | lanza una ráfaga de palabras de una misma familia |
| `p` | enciende / apaga el poeta |
| `z` | galería / panel: pantalla completa con solo el tablero y el verso, o el panel lateral |
| `c` | tema: cielo de noche / tinta sobre papel |
| `g` | guarda frases y versos en `verbia_frases.txt` |
| `r` | mundo nuevo |
| `q` | salir |

Otras opciones:

```bash
verbia --idioma es --semilla 42              # misma semilla, mismo mundo
verbia --idioma es --tema papel              # tinta sobre papel
verbia --idioma es --panel                   # con el panel lateral
verbia --idioma es --temperatura 0.9
verbia --idioma es --sin-pantalla --pasos 60 --ancho 12 --alto 14 --versos 5   # como texto, sin TUI
```

Cada opción tiene también su nombre en inglés (`--lang`, `--seed`, `--no-poet`…);
`verbia --help` las lista todas.

Arranca en **modo galería**: sin paneles, solo el tablero a pantalla completa, y cada
verso nuevo se escribe en el centro mientras el tablero se atenúa un poco detrás. Con
<kbd>z</kbd> (o arrancando con `--panel`) aparece el panel lateral con la población, las
frases y los versos del poeta. Con <kbd>c</kbd> (o `--tema papel`) se pasa del cielo de
noche a tinta sobre papel.

## ✦ Las reglas

Conway, con una capa de significado encima. Cada palabra tiene un vector
(embedding) y la "media" de sus vecinas es la suma normalizada de sus vectores.

- **Sobrevive** con 2 o 3 vecinas si *encaja* con ellas (coseno con la media > 0).
  Con 4 vecinas solo si encaja muy bien (> 0.32).
- **Muere por repetitiva** si se parece demasiado a sus vecinas (coseno ≥ 0.62):
  un barrio de sinónimos no dura.
- **Muere de vieja**: a partir de 24 pasos, un 5 % de probabilidad cada paso.
- **Nace** en una casilla vacía con 3 vecinas, o con 2 que se parezcan bastante
  pero no demasiado (coseno entre 0.42 y 0.6). La hija es la mezcla de sus madres:
  la palabra más cercana a la suma de sus vectores, sin repetir ninguna, con algo
  de ruido según la temperatura.
- **Lo que abunda, cansa**: al elegir la hija, las palabras muy repetidas en el
  tablero pierden puntos. Sin esto, un solo campo semántico se come el mundo.
- **Ráfagas**: cada 40 pasos, o si la población cae mucho, llega un grupo de
  palabras de una misma familia.

**El tablero dice**: en cada paso se buscan en las filas tramos de 3 a 5 palabras
seguidas con alguna recién nacida, y se apunta el que tenga una coherencia
intermedia (ni sopa de palabras ni lista de sinónimos).

## ✦ Cómo se ve

- **Profundidad**: la noche detrás de las palabras no es plana. Una viñeta va del violeta
  profundo del centro al casi negro de los bordes, una nebulosa muy tenue deriva por
  encima y el cielo cambia de tono muy despacio. Las recién nacidas y la frase leída
  echan un halo suave de su color.
- **Dos cielos**: `noche` (por defecto) y `papel`, crema cálido con colores de tinta y
  un grano fino, para habitaciones con luz y capturas.
- **Color por significado**: las dos componentes principales de los vectores dan
  un ángulo que recorre una paleta cíclica (cielo, lavanda, rosa, melocotón, arena,
  menta). Palabras de significado parecido comparten color y se ven "territorios".
- **Nacer y morir despacio**: el tablero se dibuja a ~30 fps aunque avance un paso
  cada 1,4 s. Las recién nacidas aparecen desde el fondo, casi blancas y en negrita;
  las que mueren se desvanecen. Con los años, las palabras se apagan y pierden color.
- **Respiración**: cada palabra late muy levemente, con su propio ritmo.
- **Polvo**: algunos puntos casi invisibles titilan en el vacío.
- **La frase leída** se resalta en dorado en el tablero. En modo galería su verso
  aparece en el centro letra a letra, cada una entrando como tinta, se queda unos
  segundos y se desvanece; luego el tablero tiene un rato de calma antes del siguiente.
- **Sin palabras cortadas**: una palabra larga se extiende sobre una casilla vecina
  vacía; solo se acorta con "…" si las dos vecinas están ocupadas.

## ✦ El léxico

Dos léxicos de palabras cotidianas, metidos en el binario: no hace falta descargar
nada para ejecutar.

- **Español**: 365 palabras (`data/es/`), con los vectores fastText de Explosion (CC0)
  que trae el modelo `es_core_news_md` de spaCy.
- **Inglés**: 367 palabras (`data/en/`), con los vectores de Explosion (CC0) que trae
  `en_core_web_lg`.

Los vectores están centrados y normalizados. Para cambiar un vocabulario, edita
`data/<idioma>/candidates.txt` y ejecuta `tools/export_vectors.py <idioma>`
(instrucciones dentro).

## ✦ Ideas para seguir

- Embeddings de un modelo de verdad (model2vec, candle) en vez de fastText.
- Modo "verso": leer también en vertical y diagonal.
- El poeta dentro del binario con candle, sin servidor aparte.
- Exportar la partida como GIF o asciinema para compartir.

<br>

<p align="center">
  <sub>
    <a href="LICENSE">MIT</a> · los vectores de palabras son los de Explosion, publicados bajo CC0
    (solo se usan las tablas de vectores, no los pipelines de spaCy que los traen)
  </sub>
</p>
