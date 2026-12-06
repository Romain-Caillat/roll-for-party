# Web client

**State** : to define

**Resolves** : [Target devices](../../rules/devices/target-devices.md)

**Question** : One responsive web app, or a web app plus a Tauri shell for the RPG?

**Options** :

- Web only: React + Vite, served by the Axum server.
- Web plus Tauri desktop for the RPG, as planned in Promptus.

**Recommendation** : Web only first; Tauri when a feature needs it.

**Diagram** :

```text
browser -> Axum serves the built client -> same API for every game
```

**Limits** : UI text goes through i18n, English keys, French translation file.

**Tickets** : -
