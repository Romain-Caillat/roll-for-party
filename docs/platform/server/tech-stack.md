# Tech stack

**State** : settled · 2026-12-06

**Resolves** : [Every game in one app](../../rules/games/every-game-in-one-app.md)

**Solution** : The Devotion stack in full, Tauri included: Rust/Axum, React, PostgreSQL 17, Bun, Tauri 2. Production runs in LXC 108 since 2026-12-06, in place of party-games ([Production deployment](../tooling/production-deployment.md)).

**Diagram** :

```text
React client (web, Tauri later) -> Axum (API + WebSocket) -> PostgreSQL 17
                         all in LXC 108, behind its Caddy and NetBird agent
```

**How** :

- Same conventions as `/mnt/storage/devotion` (workspace layout, sqlx, shadcn/ui, Tailwind 4).
- Tauri shell kept in the workspace so native apps stay possible.
- LXC 108 keeps its NetBird agent, `srv-party` policies, DNS zone and cert.
- party-games (LXC 108) and the Promptus production (PCT 105) are stopped; their last dumps are kept.

**Limits** : LXC 108 goes from 2 cores / 3 GB to 4 cores / 4 GB at the switch; the RPG may need more later. The seven party games are Next.js: they are rebuilt, not moved.

**Why** : Promptus is already rewritten on this stack; LXC 108 already has the guests' network access, name and cert.

**Tickets** : [`PLAT3`](../../tickets/platform/PLAT3-switch-lxc-108-to-roll-for-party.md)
