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

## Region labels

The optional overlays use the [Mindboggle DKT31 labels](https://github.com/templateflow/tpl-MNI152NLin2009cAsym/blob/master/atlas-DKT31_description.json)
by [Klein and Tourville (2012)](https://doi.org/10.3389/fnins.2012.00171),
curated by O. Esteban in TemplateFlow, licensed under
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
The derived region data in `regions.gz` retain that attribution and license.
The MIT license applies to code.

Run `python prepare_regions.py` after `prepare.py` with SimpleITK installed.
It checks SHA-256 digests for the 2 mm label volume, the 2009c asymmetric T1
and BrainTerm's 2009a symmetric T1. After aligning the images in physical
space, it histogram-matches their intensities and fits a diffeomorphic Demons
displacement field at 2 mm. Nearest-neighbor resampling transfers the integer
labels to the 1 mm demo grid. The packed subset stores the original label ID,
voxel coordinates and smoothed normals. This is an approximate registration
between population templates, not an individual segmentation.

To record the overlay with the existing Python preview script:
`python capture.py target/release/brainterm --region hippocampus`.

## Optional presets

These are separate local downloads, not part of the MIT-licensed code.
Check each upstream source before redistributing data or derivatives.

- [AAL for SPM12](https://zenodo.org/records/24626595), Tzourio-Mazoyer et al.
  The archive's GIN readme describes GPL terms. IDs are non-contiguous;
  the viewer assigns illustrative colors, which repeat.
- [Schaefer et al. 2018](https://github.com/ThomasYeoLab/CBIG/tree/v0.14.3-Update_Yeo2011_Schaefer2018_labelname/stable_projects/brain_parcellation/Schaefer2018_LocalGlobal),
  2 mm FSL MNI152 volumes and seven-network lookup tables. See the CBIG license.
- [Yeo et al. 2011](https://zenodo.org/records/24531234), liberal masks and
  original color tables (Zenodo lists CC BY 4.0).
- [Power et al. 2011](https://doi.org/10.1016/j.neuron.2011.09.006),
  [264 MNI coordinates via Nilearn](https://github.com/nilearn/nilearn/blob/main/nilearn/datasets/data/power_2011.csv).
  Sphere colors do not encode networks.

Unlike the bundled DKT subset, these presets use MNI physical coordinates
without nonlinear correction between template variants. Dense maps use nearest
neighbors on the 1 mm demo grid (RAS origin at voxel 98,134,72). A shared
MNI frame doesn't guarantee matching cortical boundaries. Use for qualitative
exploration only. For precise alignment, provide a registered scan/label pair.
