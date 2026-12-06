# Evenings and scores

**State** : settled · 2026-12-06

**Resolves** : [An evening has a winner](../../rules/evenings/an-evening-has-a-winner.md)

**Solution** : Players and the TV join an evening once with its code. The host launches each game and everyone in it is pulled in; at the end, points are added and everyone returns to the evening room.

**Diagram** :

```text
host: start evening -> code ABCD -> TV and players join once
host: pick game (+ players if it has a max) -> all pulled in -> result -> points
  -> evening room (players, live ranking, games played) -> next game ... -> host ends -> winner
```

**How** :

- Latecomers join at 0 points and play from the next game.
- When a game takes fewer players than present, the host picks them; only they score.
- The TV shows the evening room ranking between games.
- Only the host launches games and ends the evening; if the host leaves, the next player takes over.
- Evenings and results are stored for the profile history and stats.

**Tickets** : [`CORE3`](../../tickets/core/CORE3-run-evenings-and-scores.md)
