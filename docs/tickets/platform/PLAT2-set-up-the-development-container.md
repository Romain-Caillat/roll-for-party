# PLAT2 · Set up the development container

**State** : to do · Base

**Implements** : [Development environment](../../platform/tooling/development-environment.md)

**Goal** : The repo builds and its tests run inside PCT 105, never on the Proxmox host, and Promptus production is gone.

**Scope** :

- Add a mount of `/mnt/storage/roll-for-party` at the same path on PCT 105.
- Check Rust, Bun and Docker versions against the Devotion toolchain.
- Remove Promptus production: its containers on PCT 105, `promptus` cert-sync line, gitops entry, `promptus.` router on PCT 100.
- Update `/mnt/storage/CLAUDE.md` where it describes PCT 105.

**Done when** : `pct exec 105 -- bash -lc 'cd /mnt/storage/roll-for-party && cargo --version && bun --version'` succeeds, and no Promptus production process or cron line remains.

**Start** : PCT 105 config (`pct config 105`), `tls/cert-sync.cron`, `gitops/projects.yaml`.
