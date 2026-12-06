# Game modules

**State** : settled · 2026-12-06

**Resolves** : [Every game in one app](../../rules/games/every-game-in-one-app.md), [Game catalog](../../rules/games/game-catalog.md), [An evening has a winner](../../rules/evenings/an-evening-has-a-winner.md)

**Solution** : One module per game behind a shared contract, inside one server. A game knows the contract, never another game; adding or removing a game touches neither the platform nor the other games.

**Diagram** :

```text
platform: accounts, sessions, WebSocket, storage, evenings
   └── contract: state, actions, player view, TV view, end-of-game result (optional)
         ├── games/undercover   ├── games/blackjack   └── games/rpg
```

**How** :

- A game is a Rust crate under `games/<id>` and a front folder; registered in one place.
- The end-of-game result feeds evenings; a game may not report one (the RPG may not).
- The result format is set by [An evening has a winner](../../rules/evenings/an-evening-has-a-winner.md).

**Why** : Many games, each must change or leave without breaking the others.

**Tickets** : [`GAME1`](../../tickets/games/GAME1-rebuild-puissance-4.md), [`GAME2`](../../tickets/games/GAME2-rebuild-wordle.md)
