"""Builds data/<lang>/words.txt and data/<lang>/vectors.bin from data/<lang>/candidates.txt.

Uses the word vectors that ship with spaCy models:

    pip install spacy
    python -m spacy download en_core_web_lg     # English (the md model shares vectors between words)
    python -m spacy download es_core_news_md    # Spanish
    python tools/export_vectors.py en           # or: es

Add or remove words in data/<lang>/candidates.txt and run it again; then
`cargo build --release` and the binary carries the new lexicon.

Format of vectors.bin: two little-endian u32 (rows, dimensions), then the rows as
little-endian f32, centred and normalized.
"""
import struct
import sys
from pathlib import Path

import numpy as np
import spacy

MODELS = {"en": "en_core_web_lg", "es": "es_core_news_md"}

lang = sys.argv[1] if len(sys.argv) > 1 else "en"
if lang not in MODELS:
    sys.exit(f"unknown language {lang!r}: expected one of {', '.join(MODELS)}")
ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data" / lang
nlp = spacy.load(MODELS[lang])
vectors = nlp.vocab.vectors

words, rows, seen = [], set(), set()
for line in (DATA / "candidates.txt").read_text(encoding="utf-8").splitlines():
    w = line.strip()
    if not w or w in seen:
        continue
    seen.add(w)
    key = nlp.vocab.strings.add(w)
    if key not in vectors.key2row:
        print("no vector:", w)
        continue
    row = vectors.key2row[key]
    if row in rows:  # the model shares one vector between rare words: skip duplicates
        print("shared vector, skipped:", w)
        continue
    rows.add(row)
    words.append((w, row))

M = np.stack([vectors.data[r] for _, r in words]).astype(np.float32)
M -= M.mean(axis=0)
M /= np.linalg.norm(M, axis=1, keepdims=True)

(DATA / "words.txt").write_text("\n".join(w for w, _ in words) + "\n", encoding="utf-8")
(DATA / "vectors.bin").write_bytes(struct.pack("<II", *M.shape) + M.tobytes())
print(f"{len(words)} words exported to {DATA.relative_to(ROOT)}")
