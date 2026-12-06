# Sessions survive a restart

**State** : settled · 2026-12-06

**Rule** : A running game, evening or RPG chapter survives a server restart or a deployment: players reconnect where they were.

**Diagram** :

```text
move -> server -> PostgreSQL -> restart -> session reloaded -> players reconnect
```

**Details** :

- party-games keeps games in memory today: every deploy ends them. Not reproduced.
- Deployments go through `gitops/` on the host.

**Why** : The RPG resumes between evenings anyway, and auto-deploy must not cut a game short.

**Impacts** : Every game stores its state in PostgreSQL; the session layer reloads it.

**Resolved by** : [Realtime sessions](../../platform/server/realtime-sessions.md)
