# The lobby is a living picture

**State** : provisional · 2026-12-06

**Rule** : The lobby shows the tavern as one picture where each game is an element (a table, a banner, an arcade cabinet). Games are picked from a menu; on PC, pointing at a game in the menu darkens the picture and outlines its element in white.

**Diagram** :

```text
+------------------------------------+----------------+
|  tavern picture                    |  Undercover    |
|  (dimmed)  [banner, white edge] <- | > Codenames    |
|                                    |  Blackjack     |
+------------------------------------+----------------+
```

**Details** :

- The picture never carries the selection: the menu does, on every device.
- Phone: menu first, the picture as a header or background.
- A new game takes an element of the picture; a new table is not required.

**Why** : The picture makes it feel like a game; a menu stays usable on a phone.

**Impacts** : The tavern art is cut into one highlightable layer per game.

**Resolved by** : [Lobby screen](../../platform/client/lobby-screen.md)
