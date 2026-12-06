# Production deployment

**State** : provisional · 2026-12-06

**Resolves** : [Every game in one app](../../rules/games/every-game-in-one-app.md)

**Solution** : LXC 108 runs one Docker image built from this repo's `Dockerfile`, next to PostgreSQL 17 and Caddy. The host deploys `origin/main` every five minutes through `gitops/`.

**Diagram** :

```text
push main -> host gitops-deploy (*/5) -> rfp-deploy: fetch, pg_dump, build in LXC 108
NetBird peer -> Caddy :443 (nb-gate) -> rfp:current on 127.0.0.1:3000 -> postgres
```

**How** :

- Stack files in the homeserver repo, `/mnt/storage/rfp/` (`mp1` -> `/opt/rfp`): compose, Caddyfile, `deploy.sh`; `app/` is a clone of this repo, `.env` holds the database password.
- The image serves the built front (`FRONT_DIR`) and applies migrations at start; its healthcheck is `GET /api/health`.
- Each deploy dumps the database to `backups/` (20 kept), keeps `rfp:previous`, and rolls the image back when the healthcheck fails.
- Logs: `/var/log/rfp-deploy.log`; a failed commit waits in `/var/lib/rfp-deploy/failed` and is not retried.
- Same name, cert, NetBird agent and policies as party-games had: `party.secretofarasgrasa.com`.

**Limits** : A failed deploy never rolls the database back. The Rust build runs in LXC 108 and takes its 4 cores for a few minutes.

**Why** : The party-games pattern, already proven on this container, with the build cache kept between deploys.

**Tickets** : -
