# TV view

**State** : settled · 2026-12-06

**Resolves** : [Target devices](../../rules/devices/target-devices.md)

**Solution** : The TV opens `/tv` and types the evening code. It joins as a screen, read-only and without identity: it never plays, scores or appears in stats. It is reached by a PC on NetBird anywhere, or by the TV's own browser on Romain's LAN.

**Diagram** :

```text
PC on NetBird ----------------> Caddy (NetBird only) --> /tv
TV browser on 192.168.1.x ----> Caddy (LAN allowed for /tv and its API only) --> /tv
LAN DNS: dnsmasq party.secretofarasgrasa.com -> 192.168.1.183
```

**How** :

- `/tv` shows the evening room (ranking) between games and the game's TV view during one.
- A TV holds a screen token tied to one evening; it cannot launch, play or read profiles.
- Everything else stays NetBird only (403 from the LAN).

**Limits** : Any LAN device that knows a running evening code can watch it. Evenings away from home need a PC with NetBird.

**Why** : Evenings happen at Romain's place, where the TV has a browser but no NetBird.

**Tickets** : [`CORE4`](../../tickets/core/CORE4-show-the-evening-on-the-tv.md)
