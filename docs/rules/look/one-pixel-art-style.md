# One pixel-art style

**State** : to define

**Question** : Do the party games and the RPG share one pixel-art style?

**Options** :

- One style: same palette, scale and fonts everywhere, the lobby reads as one product.
- Two styles: party games bright and simple, the RPG keeps its HD-2D look from Promptus.

**Recommendation** : One shared frame (palette, fonts, UI kit), each game free inside it.

**Diagram** :

```text
shared frame (palette, fonts, UI kit) -> party game art | RPG HD-2D art
```

**Why** : Fixes the PixelLab references before any asset is generated.

**Impacts** : PixelLab style references, UI kit, reuse of existing Promptus sprites.

**Resolved by** : [PixelLab pipeline](../../platform/art/pixellab-pipeline.md)
