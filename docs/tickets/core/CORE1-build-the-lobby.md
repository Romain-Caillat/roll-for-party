# CORE1 · Build the lobby

**State** : in progress · built and tested in dev; to verify over NetBird after PLAT3; hover outlines a rough box, not the object shape yet

**Implements** : [Lobby screen](../../platform/client/lobby-screen.md)

**Goal** : A player opens the app over NetBird, sees the tavern and the menu, and can create a game, join one by code, or start an evening.

**Diagram** :

```text
open app -> signed in (nb-gate) -> lobby -> create game -> code shown
                                         -> join with code -> game
                                         -> start evening -> evening
```

**Scope** :

- Top bar: avatar and name (link to profile), current evening banner.
- Menu: join by code, start an evening, list of rebuilt games from the module registry.
- Tavern picture cut into one layer per game element; hover dims the rest and outlines the element in white (PC).
- Phone layout in one column with the picture as a header strip; i18n, French translation.
- Risk: cutting layers from the PixelLab scene by hand; fallback is regenerating elements as separate objects.

**Done when** : On a phone and on a PC over NetBird, a player creates a game, a second player joins it with the code, and hovering a game on PC outlines its element in white.

**Start** : Mockup `docs/design/samples/lobby-highlight.html`, scene `docs/design/samples/lobby-tavern.png`; needs `PLAT1` and `PLAT2`.
