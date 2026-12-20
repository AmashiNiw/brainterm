# Atlas and recording

The built-in demo derives from the [ICBM 152 nonlinear symmetric 2009a atlas](https://www.bic.mni.mcgill.ca/ServicesAtlases/ICBM152NLin2009)
distributed via [Nilearn](https://github.com/nilearn/nilearn/tree/main/nilearn/datasets/data).
See the atlas page for citations, permission and warranty terms.

Copyright (C) 1993–2004 Louis Collins, McConnell Brain Imaging Centre, Montreal Neurological Institute, McGill University.

The MIT license covers the code, not the bundled atlas derivatives
(`brain.bin`, `atlas.gz` and the MRI imagery in the demo). Keep the copyright
notice above when redistributing them.

## Rebuild the atlas

In a source checkout, run `python prepare.py` with NumPy, SciPy and nibabel.
This downloads three maps if missing and verifies each SHA-256 digest.
It writes the smoothed tissue surface (threshold 0.74) to `brain.bin` and the
masked T1 grid (threshold 0.28, holes filled) to `atlas.gz`. Recompile to embed them.

## Record the tour

With Python, Pillow and Matplotlib installed:

```sh
cargo build --release --locked
python capture.py target/release/brainterm
```

The script decodes the 96 ANSI frames emitted by `brainterm --tour` at
152 × 72 terminal cells. It draws each half-block as a square pixel, adds
the command and slice readout, and pauses at the midline. For a plain
rotation without captions use `brainterm --capture > rotation.ansi`.
Both commands write terminal escapes, not video files.
