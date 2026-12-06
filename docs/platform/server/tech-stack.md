# Tech stack

**State** : to define

**Resolves** : [Every game in one app](../../rules/games/every-game-in-one-app.md)

**Question** : "The Devotion stack" means the technology, the host, or both?

**Options** :

- Technology: Rust/Axum + React + PostgreSQL + Bun, Devotion conventions, in its own LXC (or LXC 108 at the switch).
- Host: run inside LXC 104 next to Devotion, sharing its PostgreSQL.
- Both.

**Recommendation** : Technology only, own LXC. Promptus is already rewritten on that stack; sharing Devotion's host couples two unrelated outages.

**Diagram** :

```text
React client -> Axum (API + WebSocket) -> PostgreSQL 17
```

**Limits** : The seven party games are Next.js today: they are rebuilt, not moved.

**Tickets** : [`PLAT1`](../../tickets/platform/PLAT1-scaffold-the-workspace.md)
