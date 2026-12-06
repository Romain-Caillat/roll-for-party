# PLAT2 · Set up the development container

**State** : blocked · Development environment to define

**Implements** : [Development environment](../../platform/tooling/development-environment.md)

**Goal** : The repo builds and its tests run inside an LXC, never on the Proxmox host.

**Scope** :

- Mount `/mnt/storage/roll-for-party` at the same path.
- Rust, Bun, Docker for PostgreSQL.
- Document the run command in the sheet.

**Done when** : `pct exec <id> -- bash -lc 'cd /mnt/storage/roll-for-party && cargo --version && bun --version'` succeeds.

**Start** : PCT 105 config (`pct config 105`).
