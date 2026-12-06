# PLAT3 · Switch LXC 108 to Roll for Party

**State** : in progress · deployed 2026-12-06, party-games stopped; to verify a guest playing over NetBird

**Implements** : [Tech stack](../../platform/server/tech-stack.md)

**Goal** : `party.secretofarasgrasa.com` serves Roll for Party as soon as Puissance 4 works; the other games arrive one by one.

**Scope** :

- Resize LXC 108 from 2 cores / 3 GB to 4 cores / 4 GB.
- Stop party-games and its auto-deploy; keep its last dump in `party/backups/`.
- Deploy Roll for Party through `gitops/` (`projects.yaml`), keep Caddy, NetBird agent, DNS zone and cert.
- Update `/mnt/storage/CLAUDE.md` (Party games section) to the new stack.
- Risk: `nb-gate` must keep `192.168.1.183` in its trusted proxies; check sign-in right after the switch.

**Done when** : A guest plays Puissance 4 at `party.secretofarasgrasa.com` over NetBird, and no party-games process runs on LXC 108.

**Start** : `/mnt/storage/rfp/` (compose, Caddyfile, deploy.sh), `gitops/projects.yaml`, `/var/log/rfp-deploy.log`.
