# Decision log

Keep decisions in chronological order, oldest first. Leave an earlier entry
as written if a later decision contradicts it. Append the reversing entry,
link back to the original, and add the pair to the Reversals table.

Keep this log out of automatic agent context. Use the documentation pages for
current decisions and read this log when you need their history.

## Reversals

| Original decision | Reversing decision |
|---|---|

## Entries

Use a dated heading with a short decision name so entries can link to one
another. Record each entry in this format.

`date · decision · why · cost · where it lives`

Use an ISO date and link to the page, ticket or code where the decision lives.

### 2026-12-06 · Start Roll for Party

2026-12-06 · Merge party-games and DnD-promptus into one platform on the Devotion stack, and redo the party-games look with PixelLab · one account, one app, one deployment instead of two stacks · both games rebuilt rather than moved · [Project vision](docs/vision.md)

### 2026-12-06 · Adopt doc-kit

2026-12-06 · Project docs follow doc-kit (rules, sheets, tickets, decision log), English everywhere in the repo, discussion in French · continuity across sessions and accounts without a status file · every page fits one screen, checks run before commit · [Documentation map](docs/index.md), `CLAUDE.md`

### 2026-12-06 · Source projects stay read-only

2026-12-06 · Never edit party-games or DnD-promptus from here; read and rebuild · party-games is live and auto-deploys `main` · nothing reused without a ticket · `CLAUDE.md`, *Source projects are read-only*

### 2026-12-06 · Devotion stack with Tauri, production in LXC 108

2026-12-06 · Full Devotion stack including the Tauri shell; production in LXC 108 (party-games), PCT 105 (Promptus) becomes the dev container, both old productions decommissioned · Tauri keeps native apps possible; LXC 108 already has the guests' NetBird access, name and cert · LXC 108 must be resized · [Tech stack](docs/platform/server/tech-stack.md), [Development environment](docs/platform/tooling/development-environment.md)

### 2026-12-06 · Phone, PC and TV

2026-12-06 · Every game on phone and PC; a TV joins as a shared screen for the RPG table and the evening ranking · managing the three screens is what one platform brings; Promptus had frozen the TV, this brings it back · a TV view per game that needs one, RPG controls wait for the RPG design · [Target devices](docs/rules/devices/target-devices.md), [Web client](docs/platform/client/web-client.md)

### 2026-12-06 · Sessions in PostgreSQL over WebSocket

2026-12-06 · Game state in PostgreSQL, updates over WebSocket, deployment through `gitops/` · party-games loses every running game at each deploy; the RPG must resume between evenings · a database write per move · [Realtime sessions](docs/platform/server/realtime-sessions.md)

### 2026-12-06 · One module per game

2026-12-06 · Each game is a module behind a shared contract inside one server, with an optional end-of-game result for evenings · many games that must stay independent; one service per game would mean as many deployments and auth setups · the contract must cover every game, the RPG included · [Game modules](docs/platform/server/game-modules.md)

### 2026-12-06 · Evening points by rank

2026-12-06 · Games report a ranking and free stats; the platform turns rank into points (first = number of players, last = 1) · games stay ignorant of evening rules, the scale can change alone · two-player games weigh less · [An evening has a winner](docs/rules/evenings/an-evening-has-a-winner.md)

### 2026-12-06 · Keep every game

2026-12-06 · Keep the fourteen party games, some reworked; the party-games "JDR / DnD" sheets feed the RPG design instead of staying a game · everything played today stays playable · fifteen modules to rebuild before the switch · [Game catalog](docs/rules/games/game-catalog.md)

### 2026-12-06 · A game-like art direction, characters for players

2026-12-06 · One pixel-art direction for the whole platform that feels like a video game; players pick a character; RPG art deferred to the RPG design · the platform should feel like one game, not a website · every party game is redrawn · [One pixel-art style](docs/rules/look/one-pixel-art-style.md), [Players pick a character](docs/rules/accounts/players-pick-a-character.md)

### 2026-12-06 · Tavern with arcade energy

2026-12-06 · Art direction: a game-night tavern (wood, candles, dice) with arcade energy (neon cabinets, strong contrast); the lobby is a place where each game is a table or a cabinet · the name calls for dice and game night, and contrast keeps it readable on phone and TV · samples generated in PixelLab before anything else · [One pixel-art style](docs/rules/look/one-pixel-art-style.md)

### 2026-12-06 · Sober UI kit, lobby picture with highlights

2026-12-06 · The UI kit drops neon (wood, brass, parchment); the lobby picture never selects a game: a menu does, and on PC hovering a game lights its element (banner, cabinet, table) in the picture · picking games inside a picture is hard on a phone · the tavern art must be cut into one layer per game · [The lobby is a living picture](docs/rules/look/the-lobby-is-a-living-picture.md), [Lobby screen](docs/platform/client/lobby-screen.md)

### 2026-12-06 · Lobby highlight in white, character style deferred

2026-12-06 · Hovering a game dims the picture and draws a white outline around its element; the character style is deferred after three rejected samples (chibi, chunky side view, chunky 3/4) · Romain's call on the look · the outline must follow the element's shape, so each element needs its own layer · [Lobby screen](docs/platform/client/lobby-screen.md), [Players pick a character](docs/rules/accounts/players-pick-a-character.md)

### 2026-12-06 · Switch early, rebuild games one by one

2026-12-06 · No real users yet: LXC 108 switches to Roll for Party as soon as the first game works, the others follow one at a time, no account migration · no one loses a game in the meantime, and each game gets played for real as it lands · party-games goes offline at the switch, its last dump is kept · [Game catalog](docs/rules/games/game-catalog.md), `PLAT3`

### 2026-12-06 · Base first, then Puissance 4 and Wordle

2026-12-06 · Build the base (lobby, profiles, evenings and scores) before any game, then Puissance 4, then Wordle · the base is what every game relies on; Puissance 4 is the smallest end-to-end test, Wordle adds many players side by side · games wait for the base · `CORE1`-`CORE3`, `GAME1`, `GAME2`

### 2026-12-06 · Lobby layout

2026-12-06 · Lobby: top bar (avatar, name, evening), tavern picture, menu with join by code, start an evening, then rebuilt games only; phone in one column · one screen for every entry point, the menu grows with the games · [Lobby screen](docs/platform/client/lobby-screen.md), `CORE1`

### 2026-12-06 · Profile content

2026-12-06 · Profile: editable display name (default NetBird name), character slot, stats from stored results, evening history; no email or password · identity stays with NetBird · [Players have a profile](docs/rules/accounts/players-have-a-profile.md), `CORE2`

### 2026-12-06 · Evening flow

2026-12-06 · Join an evening once; the host launches each game and everyone is pulled in; latecomers start at 0; for small games the host picks the players and only they score; host role passes on if the host leaves · no code to type per game, fair points · [Evenings and scores](docs/platform/server/evenings-and-scores.md), `CORE3`

### 2026-12-06 · TV through the LAN

2026-12-06 · The TV joins as a read-only screen at `/tv` with the evening code, from a PC on NetBird or from the TV's own browser on Romain's LAN; only `/tv` and its API open to the LAN · evenings happen at Romain's place and the TV has no NetBird · any LAN device knowing a running code can watch; dnsmasq and Caddy change · [TV view](docs/platform/client/tv-view.md), `CORE4`

### 2026-12-06 · Art pipeline

2026-12-06 · Fixed 16-colour palette, tavern scene and sober UI kit as style references, HTML board review before commit, manifest with PixelLab id and prompt per asset · consistent look and assets that can be regenerated · rejected tries stay out of Git · [PixelLab pipeline](docs/platform/art/pixellab-pipeline.md), `ART1`

### 2026-12-06 · Switch plan

2026-12-06 · LXC 108 resized to 4 cores / 4 GB and switched when Puissance 4 works; Promptus production removed with PLAT2; party-games stopped at the switch, last dump kept · the base alone has nothing to play; PCT 105 cannot be both dev and Promptus prod · `PLAT2`, `PLAT3`

### 2026-12-06 · Puissance 4 and Wordle specs

2026-12-06 · Puissance 4 keeps its rules and adds the tavern look, series of 1/3/5, TV view, spectators; Wordle keeps its variants and settings, adds the tavern look and a colours-only TV view; Wordle spec left to Claude, Romain reviews after the first implementation of everything · games first rebuilt close to party-games, reworked from real feedback · `GAME1`, `GAME2`

### 2026-12-06 · First implementation of the base

2026-12-06 · UI kit elements trimmed to their opaque box and the baked « PLAY » painted out, so 9-slices and translated labels work; lobby hover uses rough boxes (`front/src/features/lobby/tavern.ts`), object-shaped outlines left for later · a working lobby before cutting the picture by hand · the outline is rectangular for now · `ART1`, `CORE1`

2026-12-06 · `GET /api/me` returns the open evening (top bar banner) and `dev`; in development a select sets the `rfp_dev_as` cookie to play as Ana, Bob, Cyd or Dan · two players on one machine without NetBird · `CORE1`

2026-12-06 · Puissance 4 series: best of 1, 3 or 5, stops once a player has the majority, a drawn round counts as played, equal wins rank both first, a random first player each round, any seated player starts the next round · close to party-games, simple to explain · `GAME1`

2026-12-06 · CORE1-3 and GAME1 stay `in progress` until checked over NetBird after PLAT3; CORE4 waits for the go on the LXC 108 Caddy and PCT 101 dnsmasq changes · production changes are confirmed first · `CORE4`, `PLAT3`

### 2026-12-06 · Production switch

2026-12-06 · LXC 108 runs Roll for Party from one Docker image (this repo's `Dockerfile`), stack files in the homeserver repo `/mnt/storage/rfp/` on `mp1`, deployed by `gitops` like party-games was; rootfs grown to 20 GB for the Rust build cache; party-games stopped with its volume, image and last dump kept, no account carried over · the proven party-games pattern, a fresh database for a new platform · `PLAT3`
