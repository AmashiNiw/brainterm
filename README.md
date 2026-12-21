# BrainTerm

Rotate a brain in your terminal. Cut through the surface to see the MRI underneath.

![A sagittal cut through the ICBM 152 atlas, followed by a rotation of the cortical surface](brainterm.gif)

Each character is two pixels. The foreground and background of `▀` carry the
top and bottom colors. All rendering runs on the CPU, so you can open a
scan over SSH without forwarding a desktop.

| Hippocampus | Schaefer · 400 parcels |
| :---: | :---: |
| ![Both hippocampi highlighted through the cortex](docs/atlas/hippocampus.gif) | ![Schaefer parcels colored by network](docs/atlas/schaefer400.gif) |
| `brainterm --region hippocampus` | `brainterm --atlas schaefer400` |
| **Power · 264 nodes** | **Yeo · 7 networks** |
| ![Power coordinates shown as 3 mm spheres](docs/atlas/power264.gif) | ![Yeo cortical networks](docs/atlas/yeo7.gif) |
| `brainterm --atlas power264 --radius 3` | `brainterm --atlas yeo7` |

The hippocampus comes bundled. [Set up the other atlases](#optional-atlases) once to use them offline.

## Try it

With a current stable Rust toolchain:

```sh
cargo install brainterm --locked
brainterm
```

To install from a source checkout instead, use `cargo install --path . --locked`.

Press **c** to stop at the midline. Tap **]** a few times to move the slice,
then **←** to see where it meets the folded surface. Press **r** to start over.

The demo is built into the binary. Use a monospace font. If the image looks coarse, reduce the font size to fit more cells.
The viewer uses up to 192 columns and 98 rows.

### Terminal colors

BrainTerm uses 256 colors in Apple Terminal and full RGB in terminals
that advertise truecolor. If a remote session hides the terminal's
capabilities, set `BRAINTERM_COLOR` to `256` or `truecolor` before opening
the viewer.

```sh
BRAINTERM_COLOR=256 brainterm --region hippocampus
BRAINTERM_COLOR=truecolor brainterm
```

The override affects terminal output only. Redirected `--capture` and
`--tour` streams keep their RGB escape sequences for recording tools.

## Save a rotation

```sh
brainterm --export brain.gif
brainterm --region hippocampus --export hippocampus.gif
brainterm subject_T1w.nii.gz --threshold 100 --export subject.gif
```

Export runs without a terminal, Python or a screen recorder. It uses the same
renderer as the viewer and writes a 456 × 432 GIF with a shared palette.
One turn takes 6.72 seconds (96 frames). It loops continuously and won't
overwrite an existing file. The cutaway tour above is a separate
[scripted recording](DATA.md#record-the-tour).

## Highlight a region

```sh
brainterm --list-regions
brainterm --region hippocampus
```

Orange shows the selected structure through the translucent brain. Press **c**
to remove the right half at the midline. The left hippocampus is still visible
behind the cut face: this is a projection, not a contour on the slice.

The [Mindboggle labels](DATA.md#region-labels) apply only to the bundled atlas.
BrainTerm won't overlay them on a personal scan.

## Optional atlases

From the checkout, prepare only the maps you need. Downloads are checksum
verified. Python is needed for this step, not for viewing.

```sh
python -m pip install numpy scipy nibabel
python prepare_atlases.py aal schaefer400 yeo7 power264
brainterm --atlas aal --region hippocampus
brainterm --atlas schaefer400 --network Default --export default.gif
brainterm --atlas yeo7 --list-regions
brainterm --atlas power264 --radius 3
```

Omit the selection to see all parcels. Select by ID or name with `--region`.
AAL names without the final `_L` or `_R` select both sides. Schaefer supports
100 through 1000 parcels in increments of 100, using seven network assignments.
Yeo supports 7 or 17 networks. Power nodes are spheres, not parcel boundaries;
the radius defaults to 5 mm (1–12). Overlap goes to the closest center.

Preset alignment is approximate. See [data sources and limitations](DATA.md).
The default cache is `~/.cache/brainterm`; set `BRAINTERM_ATLASES` to override it
for both the preparation script and the viewer.

## Custom labels

```sh
brainterm scan.nii.gz --atlas mask.nii.gz --labels labels.tsv
```

Supply an already registered 3D integer label map on the scan's exact grid
(same dimensions, units and affine). Zero is background; positive IDs run up
to 65535. The optional TSV uses two columns (index, name), five (add RGB
bytes), or six (add network). See [example](examples/subcortical.tsv).
Unlisted IDs get generated names. Grid checks can't establish registration
quality. Small labels can disappear when sampled onto the display grid.

## Open a scan

```sh
brainterm subject_T1w.nii.gz
```

Use a skull-stripped 3D NIfTI-1 image when possible. If you see a head instead
of a brain, BrainTerm is drawing the scalp. Raising the intensity threshold
can hide weak signal, but it won't remove the skull reliably.

```sh
brainterm subject_T1w.nii.gz --threshold 100
```

The threshold runs from 1 to 255 relative to the brightest positive voxel.
The default is 75. It affects the surface, not the slice.

| Key | Action |
| --- | --- |
| Arrow keys | Rotate or tilt; stops automatic rotation |
| Space | Pause or resume rotation |
| `+` / `-` | Zoom |
| `c` | Cycle sagittal → coronal → axial → uncut |
| `[` / `]` | Move the cut by two display voxels |
| `r` | Reset the view |
| `q` or Esc | Quit |

## What you're seeing

The demo pairs a surface derived from gray and white matter probability maps
with a T1 image from the same [ICBM 152 atlas](DATA.md). It's an average of
many brains. The pale blue cut face shows T1 intensity, not a tissue label.

For your own scans, BrainTerm reads the sform, falling back to the qform.
It centers the volume, reorients it to RAS and samples a coarse isotropic grid
using nearest neighbors. The renderer shades surface points and smooths small
depth gaps. The slice number is an offset from the display center, not a
scanner coordinate. This is a preview tool, not a diagnostic viewer.

Use trusted scalar `.nii` or `.nii.gz` files up to 64 Mi voxels with positive
signal. Extract one frame from a 4D series first. Unmasked scans can reveal
facial features; check your data before sharing a recording.

## Development

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
```

The [data and recording notes](DATA.md) explain how to rebuild the atlas
and the GIF. Python is used for those scripts and optional atlas preparation, not native GIF export.

## License

The code is [MIT licensed](LICENSE). The bundled MRI data and atlas images
retain the [McGill attribution and terms](DATA.md).
