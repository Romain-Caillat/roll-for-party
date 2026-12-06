# Sessions survive a restart

**State** : to define

**Question** : Does a running game survive a server restart or a deployment?

**Options** :

- No: game state in memory, as in party-games today. A deploy ends every running game.
- Yes: game state in PostgreSQL. Costs a write per move; Promptus needs it anyway for chapters.

**Recommendation** : Yes. Auto-deploy runs every five minutes, so in-memory state will cut games short.

**Diagram** :

```text
move -> server -> PostgreSQL -> restart -> session reloaded
```

**Why** : Decides the shape of the session store before any game is rebuilt.

**Impacts** : Session store design, deployment timing.

**Resolved by** : [Realtime sessions](../../platform/server/realtime-sessions.md)
