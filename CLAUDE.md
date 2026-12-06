# CLAUDE.md

Project rules for Claude Code in this repository.

@.claude/rules/agent.md
@.claude/rules/writing.md

## Project

**Roll for Party** merges two existing projects into one platform: one account, one lobby,
one app, one deployment. The product on one page: [Project vision](docs/vision.md).

| Source project | What it is | Where |
|---|---|---|
| party-games | Seven multiplayer party games, live on LXC 108 | `/mnt/storage/party/app`, repo `Romain-Caillat/party-games` |
| DnD-promptus | Remote tactical RPG narrated by the game, rewrite in progress | `/mnt/storage/DnD-promptus`, repo `Romain-Caillat/DnD-promptus` |

The party games get a new pixel-art look made with PixelLab (MCP server `pixellab`).

## Source projects are read-only

- ⛔ Never modify `/mnt/storage/party/` or `/mnt/storage/DnD-promptus/` from this project.
  party-games is in production and auto-deploys `main` every five minutes.
- Read their code, rules (`GAMES.md`, `docs/rules/` of promptus, written `docs/regles/`) and tests,
  then rebuild here. Nothing is copied file by file without a ticket saying so.
- Before rebuilding a part, read the matching section of that project's `MEMORY.md` or `CLAUDE.md`:
  their traps already cost days.

## Documentation

Start at [Documentation map](docs/index.md) for the map and templates.

- `docs/vision.md` gives the project in one page.
- `docs/rules/` records what the system guarantees, by managed object.
- `docs/platform/` records how it works, by running piece.
- `docs/tickets/` records open work, by block.
- `docs/archive/` holds retired pages and finished tickets.

Read the rule and sheet for the area you touch before coding. Follow their ticket links to
check the scope of the work. An open question is a page in state `to define`: ask, never assume.

Turn a decision made in conversation into a doc page in the same commit. Keep each fact on one
page. Cite a page or heading by name. When a fact changes, rewrite that page in place and let
Git keep its history.

Put session rules in this file. Keep decision history in `MEMORY.md` and leave it out of
automatic session context.

Before committing, update generated indexes when pages or states change, then run

```sh
python3 scripts/doc_kit.py index --write
python3 scripts/doc_kit.py check
python3 scripts/doc_kit.py citations --check
```

## Where the project stands

There is no status file. The state is read from the pages:

- open questions: rules and sheets in state `to define`, listed in the domain and piece indexes;
- next work: the [Tickets](docs/tickets/index.md) index and each ticket's state.

At the end of a session, update the states of the pages you touched and append to `MEMORY.md`
any decision taken or reversed.

## Infrastructure

Server context: `/mnt/storage/CLAUDE.md`. What matters here:

- ⛔ No Docker and no Rust on the Proxmox host. Build and run inside an LXC, see
  [Development environment](docs/platform/tooling/development-environment.md).
- Access is NetBird only. Identity comes from nb-gate (`X-NB-User`, `X-NB-Name`, `X-NB-Groups`)
  behind a Caddy `forward_auth`, see [NetBird sign-in](docs/platform/server/netbird-sign-in.md).
- HTTPS is mandatory: the session cookie is `Secure`, and over plain HTTP login fails silently.
- Deployment and Discord notifications go through `gitops/` on the host (`gitops/projects.yaml`).
