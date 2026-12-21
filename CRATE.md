# BrainTerm

Explore a 3D MRI in your terminal. Run `brainterm` for the bundled
ICBM 152 atlas or `brainterm scan.nii.gz` for a local volume.

BrainTerm uses 256 colors in Apple Terminal and full RGB in terminals
that advertise truecolor. If a remote session hides the terminal's
capabilities, set `BRAINTERM_COLOR` to `256` or `truecolor` before opening
the viewer.

To save a rotating GIF from a shell or batch job:

```sh
brainterm --export brain.gif
brainterm --region hippocampus --export hippocampus.gif
brainterm scan.nii.gz --threshold 100 --export scan.gif
```

Export uses the Rust renderer and refuses to overwrite an existing file.
Use `brainterm --list-regions` for the bundled names. For your own registered
labels, run `brainterm scan.nii.gz --atlas mask.nii.gz --labels labels.tsv`.
See the [atlas setup guide](https://github.com/AmashiNiw/brainterm#optional-atlases)
for AAL, Schaefer, Yeo and Power.

Press **c** to cut through the brain, **[** or **]** to move the slice,
and the arrow keys to rotate it. Press **c** again for the next plane.
Space toggles rotation, **+** and **-** zoom, **r** resets, **q** quits.

Use a trusted, preferably skull-stripped, 3D scalar NIfTI-1 image with a
valid spatial transform. The surface threshold defaults to 75 out of 255
relative to the brightest voxel. Change it with `--threshold 100`.
The display is resampled and shaded for exploration, not diagnostic use.

The demo uses the [ICBM 152 nonlinear symmetric 2009a atlas](https://www.bic.mni.mcgill.ca/ServicesAtlases/ICBM152NLin2009).
Copyright (C) 1993–2004 Louis Collins, McConnell Brain Imaging Centre,
Montreal Neurological Institute, McGill University.

Bundled labels are adapted from the [Mindboggle DKT31 atlas](https://doi.org/10.3389/fnins.2012.00171)
by Klein and Tourville via TemplateFlow ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)).
The code is MIT licensed. The atlas data retain their original terms.
See [data attribution](https://github.com/AmashiNiw/brainterm/blob/main/DATA.md).
