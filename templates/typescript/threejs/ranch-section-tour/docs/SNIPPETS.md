# Snippets — ranch-section-tour

Copy-paste fragments of the template's load-bearing mechanisms.
Each snippet is typechecked against the template's pinned three
version as part of the template gate — if a snippet drifts from the
API, the gate fails.

- [`snippets/progress-driver.ts`](snippets/progress-driver.ts) — the
  deterministic progress-driver core: chapter math plus the
  `?render` / `__setProgress` hook shape.
- [`snippets/ribbon-reveal.ts`](snippets/ribbon-reveal.ts) — the
  intent ribbon: a tube rebuilt from the revealed slice of a sampled
  route.
- [`snippets/scan-swap.ts`](snippets/scan-swap.ts) — the scan-mode
  material inversion: a `Points` twin of the clay scene, swapped by a
  progress ramp.
- [`snippets/hotspot-projection.ts`](snippets/hotspot-projection.ts)
  — projecting 3D anchors to DOM hotspot glyph positions each frame.
