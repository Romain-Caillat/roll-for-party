# Realtime sessions

**State** : to define

**Resolves** : [Join a session with a code](../../rules/sessions/join-a-session-with-a-code.md), [Sessions survive a restart](../../rules/sessions/sessions-survive-a-restart.md)

**Question** : How do clients get live updates, and where does game state live?

**Options** :

- Polling every 2 s and state in memory, as in party-games.
- WebSocket from Axum, as in Promptus, state in PostgreSQL.

**Recommendation** : WebSocket and PostgreSQL, one session layer shared by every game.

**Diagram** :

```text
client <-WebSocket-> Axum session hub -> game module -> PostgreSQL
```

**Tickets** : -
