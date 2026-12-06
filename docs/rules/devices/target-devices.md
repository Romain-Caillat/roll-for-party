# Target devices

**State** : provisional · 2026-12-06

**Rule** : Every game plays on a phone and on a PC. A TV can join a session as a shared screen that players watch but do not control.

**Diagram** :

```text
phone ─┐
PC ────┼─> same session <── TV (shared screen: RPG table, evening ranking)
```

**Details** :

- Party games: phone or PC, same rules, layout adapted.
- TV: the RPG table and the evening ranking first; other games when it helps.
- RPG controls per device are settled with the RPG design, which will still change.

**Why** : Covering the three screens is what makes one platform worth more than two apps.

**Impacts** : Responsive client, a TV view per game that needs one, asset sizes readable on a TV.

**Resolved by** : [Web client](../../platform/client/web-client.md), [TV view](../../platform/client/tv-view.md)
