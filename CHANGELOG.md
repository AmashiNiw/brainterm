# Changelog

## 0.2.1 — 2026-12-21

- Fix scrambled colors in Apple Terminal by switching to the 256-color palette.
- Keep RGB output in truecolor terminals. Set `BRAINTERM_COLOR=256` or
  `BRAINTERM_COLOR=truecolor` to override detection in remote sessions.

## 0.2.0 — 2026-12-21

- Highlight seven named structures on the built-in MRI with `--region`.
  Rotate, zoom and cut through the translucent surface.
- Prepare AAL, Schaefer, Yeo and Power presets once and use them offline.
  Select labels by ID, name or network. Set Power sphere radii in millimetres.
- Overlay a registered NIfTI segmentation with optional TSV names and colors.
  Mismatched grids are rejected. Presets are never applied to personal scans.
- Export a looping GIF with `--export PATH.gif`, including from a headless
  machine. Existing files are protected.

## 0.1.0

- First release: interactive terminal rendering, anatomical cutaways,
  local NIfTI-1 loading and ANSI capture.
