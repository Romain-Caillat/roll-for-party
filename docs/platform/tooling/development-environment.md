# Development environment

**State** : to define

**Resolves** : [Every game in one app](../../rules/games/every-game-in-one-app.md)

**Question** : Where does the project build and run in development?

**Options** :

- A new unprivileged LXC with Rust, Bun and Docker, mounting this repo at the same path.
- PCT 105 (Promptus dev, stopped), with a second mount for this repo.

**Recommendation** : Reuse PCT 105: same toolchain, and Promptus code moves here anyway.

**Diagram** :

```text
host edits /mnt/storage/roll-for-party -> mp -> LXC builds and runs (Postgres in Docker)
```

**Limits** : Files written from the host are uid 0: `chown -R --from=0:0 100000:100000` before building in the CT. No Node in the CT: Bun stands in.

**Tickets** : [`PLAT2`](../../tickets/platform/PLAT2-set-up-the-development-container.md)
