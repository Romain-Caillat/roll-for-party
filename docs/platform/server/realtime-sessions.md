# Realtime sessions

**State** : settled · 2026-12-06

**Resolves** : [Join a session with a code](../../rules/sessions/join-a-session-with-a-code.md), [Sessions survive a restart](../../rules/sessions/sessions-survive-a-restart.md)

**Solution** : Clients hold a WebSocket to Axum. Each move is written to PostgreSQL before the new state is pushed to the players of the session.

**Diagram** :

```text
client <-WebSocket-> Axum session hub -> game module -> PostgreSQL
                     restart: hub reloads open sessions from PostgreSQL
```

**How** :

- One session layer shared by every game: codes, join, presence, reconnection.
- Polling from party-games is dropped.
- Deployed by `gitops-deploy`, like the other projects on the host.

**Tickets** : -
