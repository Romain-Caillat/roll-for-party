# ART1 · Set up the art pipeline

**State** : done · 2026-12-06

**Implements** : [PixelLab pipeline](../../platform/art/pixellab-pipeline.md)

**Goal** : Every asset generated later matches the same palette and style, and can be traced back to its PixelLab source.

**Scope** :

- Write the palette and the style references into `front/public/art/` with the manifest.
- Import the validated assets: tavern scene, sober UI kit.
- Split the UI kit into its elements (button, icon button, avatar frame, panel) with 9-slices.
- Keep the HTML board recipe as a script for later reviews.

**Done when** : The tavern scene and the UI kit elements load from `front/public/art/` and every file has a manifest entry.

**Start** : PixelLab folder `c8aee48b-7a18-4451-af0d-72281483c7ee`, `docs/design/samples/`; needs `PLAT1`.

**Result** : `front/public/art/` holds the tavern scene, the four UI elements (blank button: the baked « PLAY » was painted over), `palette.json` and `manifest.json` with 9-slices and rough lobby boxes. `scripts/art_board.py` builds the review board. Tauri icons are still Promptus's.
