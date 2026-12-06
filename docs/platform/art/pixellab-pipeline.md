# PixelLab pipeline

**State** : settled · 2026-12-06

**Resolves** : [One pixel-art style](../../rules/look/one-pixel-art-style.md), [Players pick a character](../../rules/accounts/players-pick-a-character.md)

**Solution** : Every asset is generated with the fixed palette and the validated style references, reviewed on an HTML board, and only then committed with its PixelLab id and prompt.

**Diagram** :

```text
palette + style refs -> PixelLab (MCP) -> HTML board -> Romain validates
  -> front/public/art/<area>/<name>.png + entry in front/public/art/manifest.json
```

**How** :

- Palette: the 16 trial colours; the UI kit uses only wood, parchment and brass tones.
- Style references: the tavern scene and the sober UI kit.
- Manifest entry: file, PixelLab id, tool, prompt, palette, date.
- Rejected tries stay in PixelLab (folder « Roll for Party »), never in Git.
- Promptus lessons: animate scenery by script, AI for living subjects only, integer scale.

**Limits** : Character mode v3 takes no palette: characters are checked against it by eye.

**Tickets** : [`ART1`](../../tickets/art/ART1-set-up-the-pixellab-project.md)
