# PixelLab pipeline

**State** : to define

**Resolves** : [One pixel-art style](../../rules/look/one-pixel-art-style.md)

**Question** : How are PixelLab assets generated, reviewed and stored?

**Options** :

- One PixelLab project for Roll for Party, style references fixed first, curated PNGs committed.
- Generate per game as needed, no shared references.

**Recommendation** : One project and fixed references; raw downloads stay out of Git (`docs/design/pixellab/raw/`).

**Diagram** :

```text
style refs -> PixelLab (MCP) -> review -> curated PNG in repo -> client
```

**How** : Promptus lessons: animate scenery by script, AI only for living subjects, integer scale, PNG frames.

**Tickets** : [`ART1`](../../tickets/art/ART1-set-up-the-pixellab-project.md)
