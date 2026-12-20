# BrainTerm

Explore a 3D MRI in a truecolor terminal. Run `brainterm` for the bundled
ICBM 152 atlas or `brainterm scan.nii.gz` for a local volume.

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

The code is MIT licensed. The atlas data retain their original terms.
See [data attribution](https://github.com/AmashiNiw/brainterm/blob/main/DATA.md).
