# An evening has a winner

**State** : settled · 2026-12-06

**Rule** : The host plans an evening of several games. Each finished game gives points by rank; the ranking shows live on the TV and the winner is announced when the host ends the evening.

**Diagram** :

```text
game ends -> ranking + stats -> platform: points by rank -> evening ranking -> winner
```

**Details** :

- A game reports its final ranking (ties allowed) and free stats for the recap.
- Points: first gets as many points as there are players, last gets one.
- Only the players of a game score; players watching a two-player game get nothing.
- A game may report nothing (the RPG may not count).

**Why** : Planning an evening and seeing who wins is a goal; the platform computes points, so the scale changes without touching a game.

**Impacts** : Every party game reports a ranking; two-player games weigh less than big ones.

**Resolved by** : [Web client](../../platform/client/web-client.md), [Game modules](../../platform/server/game-modules.md), [Evenings and scores](../../platform/server/evenings-and-scores.md)
