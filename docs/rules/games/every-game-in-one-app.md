# Every game in one app

**State** : provisional · 2026-12-06

**Rule** : Every party game and the RPG are reached from the same app, at the same address, with the same lobby.

**Diagram** :

```text
party.secretofarasgrasa.com -> lobby -> Undercover | Blackjack | ... | Corsaires one-shot
```

**Why** : Centralising is the reason the project exists: one place to maintain, one place for guests.

**Impacts** : One backend, one client, one deployment replace LXC 108 and the Promptus stack.

**Resolved by** : [Tech stack](../../platform/server/tech-stack.md), [Development environment](../../platform/tooling/development-environment.md), [Production deployment](../../platform/tooling/production-deployment.md)
