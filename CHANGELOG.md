# Changelog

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
