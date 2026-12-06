# Web client

**State** : provisional · 2026-12-06

**Resolves** : [Target devices](../../rules/devices/target-devices.md), [An evening has a winner](../../rules/evenings/an-evening-has-a-winner.md)

**Solution** : One React app, responsive for phone and PC, with a TV view a browser on the TV opens by joining a session code. Tauri wraps the same app when native apps are wanted.

**Diagram** :

```text
browser (phone, PC) -> player view  ┐
browser (TV)        -> TV view      ┼-> Axum serves the built client, one API
Tauri (later)       -> same app     ┘
```

**Limits** : How the TV reaches the app: [TV view](tv-view.md). UI text goes through i18n, English keys, French translation file.

**Tickets** : -
