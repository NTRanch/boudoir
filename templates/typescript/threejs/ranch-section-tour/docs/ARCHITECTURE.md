# Architecture — ranch-section-tour

## Overview

A chaptered section tour for the Nice Thoughts Ranch: one full-bleed
Three.js canvas under a fixed type column and bottom chrome, with
content swapped per chapter. The tour is a **deterministic function
of one progress value**: `applyState(p)` for `p ∈ [0, 1]` computes
everything visible — camera, chapter copy, windmill sails, cart,
ribbons, scan inversion, brand, hotspot positions. There is no
wall-clock state in the scene.

Four chapters, equal quarters of `p`:

| # | Chapter | Scene | What moves |
|---|---------|-------|------------|
| 1 | The Homestead | house, windmill, well, yard fence | sails turn with chapter-local progress; three hotspot glyphs with callout cards |
| 2 | The Network | barn, silo, water tower, second house, fence line | cart walks the road; the intent ribbon projects the road ahead of it |
| 3 | The Provenance | the same network geometry as a point cloud | dusk-plum scan inversion; ghost cart; the road ribbon still glows ahead |
| 4 | The Barn Gate | track, gate frame, parcel, brand, one held crate | parcel rides through; the brand descends and stamps; the gate ribbon detours around the crate |

## Drivers

Three drivers feed the same `applyState(p)` path:

- **Autoplay** — `p` advances over 24 s and loops; the last 3% of
  `p` fades through the background colour so the loop restarts on
  the first frame (ambient looping).
- **Wheel scrub** — wheel deltas move `p` directly and pause
  autoplay for 5 s.
- **Chapter jumps** — prev/next, CTA, and pill clicks tween `p` to
  the target chapter start with an 800 ms cubic ease-in-out.
- **`?render` hook** — with `render` in the query string, autoplay is
  off and `window.__setProgress(p)` applies state synchronously and
  renders exactly one frame. This is the capture path for previews
  and stills, and the reason the whole scene must stay a pure
  function of `p`.

## The intent ribbon

The signature element. A tube rebuilt from the revealed slice of a
sampled route whenever the revealed set changes materially
(`createRibbon` in `src/main.ts`). In chapters 2–3 it projects the
road **ahead** of the cart — intent drawn before movement — and in
chapter 4 it bends around the held crate, so the detour is part of
the path, not an annotation.

## Scan-mode inversion

Chapter 3 reuses chapter 2's geometry: at build time every clay mesh
in the network group is mirrored into a `Points` cloud at the same
transform (`buildScanTwin`). The `scanAmount` ramp (two smoothsteps
around the chapter boundaries) lerps the background and fog from the
warm day register to dusk plum and flips which group is visible at
the midpoint; the DOM layer follows via `body.scan`. Nothing is
rebuilt at runtime.

## DOM layer

Fixed type column (kicker / headline / body / CTA) on the left,
bottom chrome (prev/next, chapter pills, primary CTA), hotspot
glyphs projected from 3D anchors each frame in chapter 1, and one
callout card. Chapter copy swaps are CSS-animated; all text is set
with `textContent`.

## Failure surface

Startup is wrapped: any throw lands in `#error` (via `textContent`)
and sets `data-three-error`. The ready contract is
`data-three-ready="true"` on `<html>`, set only after the first
frame has actually rendered — smoke tests assert on it, never on
timers.

## Disposal

One owner per resource: the renderer's animation loop, the resize
and wheel listeners, the ribbons, and every geometry/material are
disposed by the single `dispose()` returned from `createTour`,
invoked on `pagehide`.
