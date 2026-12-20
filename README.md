# BrainTerm

Rotate a brain in your terminal. Cut through the surface to see the MRI underneath.

![A sagittal cut through the ICBM 152 atlas, followed by a rotation of the cortical surface](brainterm.gif)

Each character is two pixels. The foreground and background of `▀` carry the
top and bottom colors. All rendering runs on the CPU, so you can open a
scan over SSH without forwarding a desktop.

## Try it

From the source directory with a current stable Rust toolchain:

```sh
cargo run --release --locked
```

Press **c** to stop at the midline. Tap **]** a few times to move the slice,
then **←** to see where it meets the folded surface. Press **r** to start over.

The demo is built into the binary. Use a truecolor terminal and a monospace
font. If the image looks coarse, reduce the font size to fit more cells.
The viewer uses up to 192 columns and 98 rows.

## Open a scan

```sh
cargo install --path . --locked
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
and the GIF. Python is only needed to regenerate these files.

## License

The code is [MIT licensed](LICENSE). The bundled MRI data and atlas images
retain the [McGill attribution and terms](DATA.md).
