# Lobby screen

**State** : settled · 2026-12-06

**Resolves** : [The lobby is a living picture](../../rules/look/the-lobby-is-a-living-picture.md)

**Solution** : A top bar (avatar, name, current evening), the tavern picture, and a menu: join by code, start an evening, then the games. The tavern is a background plus one transparent layer per game element.

**Diagram** :

```text
+--------------------------------------------------------+
| [avatar] name                 Evening "Friday" · 3/5   |
+---------------------------------------+----------------+
|  tavern picture                       | [Join: ____]   |
|  hover: all dimmed except the         | [Start evening]|
|  element, which gets a white outline  | Puissance 4    |
|                                       | Wordle FR  ... |
+---------------------------------------+----------------+
```

**How** :

- Avatar and name open the profile; the evening banner opens the evening.
- Clicking a game creates a session and shows its code.
- Phone: one column (top bar, actions, games), picture as a header strip.
- Only rebuilt games are listed; a game module declares its layer id.
- Layers share the picture's canvas; integer scale only.

**Limits** : Adding a game may need the picture edited (inpainting) to host its element.

**Tickets** : [`CORE1`](../../tickets/core/CORE1-build-the-lobby.md)
