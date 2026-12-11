# ranch-section-tour — boudoir catalogue template

A chaptered, scroll-scrubbed Three.js section tour of the Nice
Thoughts Ranch: a warm clay diorama kit walked by one continuous
camera path through four chapters — the homestead, the network, the
provenance (a dusk-plum scan-mode inversion of the same geometry),
and the barn gate — with a forward-projected intent ribbon, hotspot
callouts, and fade-through-background transitions that close into an
ambient loop.

- **Taxonomy:** language typescript × framework threejs × kind
  section-tour template. Homed in the boudoir catalogue at
  `templates/typescript/threejs/ranch-section-tour`; enrolled as the
  `link-record/1` entry `ranch-section-tour`.
- **Pins:** three 0.187.0 · @types/three 0.187.0 · Vite 8.4.2 ·
  TypeScript 7.0.2 · @biomejs/biome 2.6.10 · Node >= 22.
- **Entry points:** `flake.nix` (this directory — the template
  package and its metadata), `template/` (the payload: copy it and
  build), `docs/` (architecture, snippets, links).

## The tour

Scene state is a pure function of one progress value `p ∈ [0, 1]`,
split into four equal chapters. Autoplay loops over 24 s; the wheel
scrubs; pills and CTAs jump. The intent ribbon projects the road
ahead of the cart in chapters 2–3 and detours around the held crate
in chapter 4. Chapter 3 re-presents chapter 2's geometry as a
dusk-plum point cloud — the provenance view. The single warning
accent in the tour is the held crate at the barn gate.

## Gates

Run inside `template/` after copying the payload:

```sh
npm ci && npm run typecheck && npm run lint && npm run build
```

plus the snippet typecheck (`docs/snippets/*.ts` against the pinned
three), the LICENSE checksum against the canonical Apache-2.0 text
(appendix holder: Nice Thoughts Ranch), and a headless-Chromium
smoke asserting the ready contract (`data-three-ready="true"`,
canvas present, zero page errors).

Verified at landing (2026-12-10): gates recorded in
`~/workspace/mobbin-anim-templates-20261210/RECORD.md`.

## Decision tree

- Need a product/brand story told as one continuous scroll-driven
  scene walk? Use this template.
- Need the same grammar on the SFW fleet side? The wannier cell
  `fleet-section-tour` is the sibling — same grammar, different
  register and content; neither copies the other's composition,
  geometry, copy, or colours.
- Need free-orbit inspection instead of a guided path? Use a plain
  three.js scene template; this one's camera is authored, not free.
