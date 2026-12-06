# CORE4 · Show the evening on the TV

**State** : blocked · /tv and the screen token are built; the Caddy and dnsmasq changes wait for Romain's go, with PLAT3

**Implements** : [TV view](../../platform/client/tv-view.md)

**Goal** : The TV in Romain's living room shows the evening ranking and each game, from its own browser or from a PC.

**Scope** :

- `/tv` page: enter the evening code, then evening room and game TV views, readable from a sofa.
- Screen token: read-only, one evening, never a player.
- LXC 108 Caddy: a matcher before the 403 lets `192.168.1.0/24` reach `/tv`, `/api/tv*`, `/api/live`, `/assets/*`, `/art/*` only, with `X-NB-*` stripped; everything else still 403 from the LAN.
- PCT 101 dnsmasq: `party.secretofarasgrasa.com` -> `192.168.1.183`.
- Risk: the LAN opening is a new door; verify from the LAN that every other path still answers 403.

**Done when** : During a real evening, the TV's own browser shows the live ranking and a game, and a LAN request to any other path gets 403.

**Start** : needs `CORE3`; Caddyfile in `/mnt/storage/party/Caddyfile`, `docker/dnsmasq/dnsmasq.conf`.
