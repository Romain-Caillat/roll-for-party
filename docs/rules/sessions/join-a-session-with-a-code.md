# Join a session with a code

**State** : provisional · 2026-12-06

**Rule** : A host creates a session and gets a four-letter code; other players join by typing it.

**Diagram** :

```text
host: create -> code ABCD -> players: join ABCD -> lobby -> game
```

**Details** :

- Reused from party-games, where every game follows this pattern.
- A player silent for 10 seconds shows as disconnected.

**Why** : Works at a table and remotely with nothing to install or share but four letters.

**Impacts** : The RPG lobby uses the same codes.

**Resolved by** : [Realtime sessions](../../platform/server/realtime-sessions.md)
