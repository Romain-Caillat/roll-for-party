# PLAT1 · Scaffold the workspace

**State** : blocked · Tech stack to define

**Implements** : [Tech stack](../../platform/server/tech-stack.md)

**Goal** : A developer opens the app and sees a page that says whether the server and its database answer.

**Scope** :

- Cargo workspace (`back/`, `shared/`) and `front/`, Devotion conventions.
- `GET /api/health` checking PostgreSQL, one migration.
- `bun run dev`, `test`, `lint`; CI runs them with the doc checks.

**Done when** : `bun run dev` in the dev container serves the page and it shows the database as up.

**Start** : Promptus skeleton (`platform/scaffold-workspace` in its archive).
