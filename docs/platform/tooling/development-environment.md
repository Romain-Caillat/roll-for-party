# Development environment

**State** : settled · 2026-12-06

**Resolves** : [Every game in one app](../../rules/games/every-game-in-one-app.md)

**Solution** : PCT 105, the Promptus container, becomes the Roll for Party dev container. It mounts this repo at the same path and runs Rust, Bun and Docker for PostgreSQL.

**Diagram** :

```text
host edits /mnt/storage/roll-for-party -> mp -> PCT 105 builds and runs (Postgres in Docker)
```

**How** :

- Run: `pct exec 105 -- bash -lc 'cd /mnt/storage/roll-for-party && <command>'`.
- Repo on `mp1`; Rust stable, Bun 1.4, Docker 29 inside.
- Promptus production stopped 2026-12-06 (`restart=no`); its dump stays in `/root/promptus-final/`.

**Limits** : Files written from the host are uid 0: `chown -R --from=0:0 100000:100000` before building in the CT. No Node in the CT: Bun stands in. Vitest stays on 4.x.

**Why** : Same toolchain as Promptus, already installed, 4 cores and 8 GB.

**Tickets** : -
