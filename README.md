<p align="center">
  <img src="assets/banner.svg" alt="verbia" width="100%">
</p>

<p align="center">
  <b>English</b> · <a href="README.es.md">Español</a>
</p>

<p align="center">
  <i>Conway's Game of Life, but every cell is a word.</i><br>
  Words live, blend and die by how many neighbours they have <b>and by what they mean</b>.<br>
  Out of the board come phrases nobody wrote.
</p>

<p align="center">
  <img src="assets/demo.gif" alt="verbia in gallery mode: words being born and fading over a deep night background, and a local model writing a line of verse in the centre" width="100%">
</p>

<br>

<p align="center">
  <sub>THE BOARD SAYS</sub><br>
  <code>courtyard · roof · sun</code><br>
  <i>Sunlight filters through the courtyard roof, casting shadows in the cool morning glow.</i>
</p>

<p align="center">
  <code>rain · roof · door · tower</code><br>
  <i>Rain falls from the roof, down the tower.</i>
</p>

<br>

## ✦ Run it

```bash
cargo run --release
```

It takes the whole terminal: the bigger the window, the bigger the board. Best in a
terminal with true colour (iTerm2, WezTerm, Alacritty, Kitty, Ghostty, the one in
VS Code or Cursor).

It speaks **English** by default and **Spanish** with `--lang es`: the words, the poet
and the interface.

It opens in **gallery mode**: no panels, just the board filling the screen, and each
new line of verse written in the centre while the board dims a little behind it.
Press <kbd>z</kbd> (or start with `--panel`) for the side panel with the population,
the phrases and the poet's lines. Press <kbd>c</kbd> (or start with `--theme paper`)
to switch from the night sky to ink on paper.

<p align="center">
  <img src="assets/paper.png" alt="verbia with the paper theme: words in ink colours on a warm cream background" width="100%">
</p>

## ✦ The poet

The chains of words the board produces (*rain water spoon mouth empty*) have no
grammar: the automaton knows about meaning, not syntax. The poet is a small language
model running on your machine that turns them into a line of verse, using those words
and adding only articles, prepositions and verb endings. A line that brings in words
of its own is thrown away.

With [Ollama](https://ollama.com):

```bash
ollama pull qwen2.5:1.5b      # ~1 GB, fine on a CPU
cargo run --release
```

verbia talks to any server with an OpenAI-compatible API, so llama.cpp
(`llama-server`) and LM Studio work too:

```bash
verbia --poet http://localhost:8080/v1 --model whatever
verbia --model qwen2.5:3b     # better lines, slower
verbia --no-poet              # just the board
```

Without a server the board keeps running, and the side panel says so.

<table align="center">
  <tr><th>Key</th><th>What it does</th></tr>
  <tr><td><kbd>space</kbd></td><td>pause</td></tr>
  <tr><td><kbd>+</kbd> <kbd>-</kbd></td><td>faster / slower (1.4 s per step by default)</td></tr>
  <tr><td><kbd>t</kbd></td><td>temperature: 0.2 → 0.5 → 0.9, how much chance there is in a birth</td></tr>
  <tr><td><kbd>s</kbd></td><td>drop a burst of words from one family</td></tr>
  <tr><td><kbd>p</kbd></td><td>turn the poet on / off</td></tr>
  <tr><td><kbd>z</kbd></td><td>gallery / panel: full screen with just the board and the verse, or the side panel</td></tr>
  <tr><td><kbd>c</kbd></td><td>theme: night sky / ink on paper</td></tr>
  <tr><td><kbd>g</kbd></td><td>save phrases and lines to <code>verbia_phrases.txt</code></td></tr>
  <tr><td><kbd>r</kbd></td><td>new world</td></tr>
  <tr><td><kbd>q</kbd></td><td>quit</td></tr>
</table>

```bash
verbia --lang es                 # Spanish words, poet and interface
verbia --seed 119                # same seed, same world (the one in the GIF)
verbia --theme paper             # ink on paper
verbia --panel                   # with the side panel
verbia --temperature 0.9
verbia --headless --steps 60 --width 12 --height 14 --lines 5   # plain text, no TUI
```

Every option also answers to its Spanish name (`--idioma`, `--semilla`, `--sin-poeta`…);
`verbia --help` lists them all.

## ✦ The rules

Conway, with a layer of meaning on top. Every word has a vector (an embedding), and
the "average" of its neighbours is the normalized sum of their vectors.

| | |
|---|---|
| **Survives** | with 2 or 3 neighbours if it *fits* them (cosine with their average > 0); with 4, only if it fits very well (> 0.32) |
| **Dies of repetition** | if it is too close to its neighbours (cosine ≥ 0.62): a neighbourhood of synonyms does not last |
| **Dies of old age** | from 24 steps on, a 5 % chance every step |
| **Is born** | in an empty cell with 3 neighbours, or with 2 that are alike but not too much (cosine 0.42–0.6). The child is a blend of its parents: the word closest to the sum of their vectors, never one of them, with some noise set by the temperature |
| **Gets tiring** | when choosing a child, words that are already common on the board lose points. Without this, one semantic field eats the world |
| **Bursts** | every 40 steps, or when the population drops a lot, a family of words arrives |

**What the board says**: at each step verbia looks along the rows for runs of 3 to 5
consecutive words that include a newborn, and keeps the one with middling coherence:
neither word salad nor a list of synonyms.

## ✦ How it looks

- **Depth.** The night behind the words is not flat: a vignette fades from deep violet
  in the centre to near black at the edges, a very faint nebula drifts across it and
  the sky slowly changes hue. Newborn words and the phrase being read cast a soft halo
  of their own colour.
- **Two skies.** `night` (the default) and `paper`, warm cream with ink colours and a
  fine grain, for bright rooms and screenshots.
- **Colour by meaning.** The two principal components of the vectors give an angle
  around a cyclic palette (sky, lavender, pink, peach, sand, mint). Words with similar
  meanings share a colour, and territories appear.
- **Slow births and deaths.** The board is drawn at ~30 fps though it moves one step
  every 1.4 s. Newborns rise from the background, almost white and in bold; the dead
  fade out. As they age, words dim and lose their colour.
- **Breathing.** Every word pulses very slightly, at its own rhythm.
- **Dust.** A few barely visible dots twinkle in the empty space.
- **The phrase that was read** glows gold on the board. In gallery mode its line of
  verse appears in the centre letter by letter, each one fading in like ink, holds for
  a few seconds and fades away; then the board gets some quiet time before the next.
- **No cut words.** A long word spills over into an empty neighbouring cell; it is
  shortened with "…" only when both neighbours are taken.

## ✦ The lexicon

Two lexicons of everyday words, embedded in the binary: there is nothing to download
to run it.

- **English**: 367 words (`data/en/`), with the Explosion vectors (CC0) that ship
  with spaCy's `en_core_web_lg`.
- **Spanish**: 365 words (`data/es/`), with the Explosion fastText vectors (CC0) that
  ship with spaCy's `es_core_news_md`.

The vectors are centred and normalized. To change a vocabulary, edit
`data/<lang>/candidates.txt` and run `tools/export_vectors.py <lang>` (instructions
inside).

## ✦ Ideas for later

- Embeddings from a real model (model2vec, candle) instead of fastText.
- A "verse" mode: read vertically and diagonally too.
- The poet inside the binary with candle, with no separate server.
- Export a game as a GIF or an asciinema recording, from inside verbia.

<br>

<p align="center">
  <sub>
    <a href="LICENSE">MIT</a> · the word vectors are Explosion's, released under CC0
    (only the vector tables are used, not the spaCy pipelines they ship with)
  </sub>
</p>
