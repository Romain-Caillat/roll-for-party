# Profile screen

**State** : settled · 2026-12-06

**Resolves** : [Players have a profile](../../rules/accounts/players-have-a-profile.md)

**Solution** : The avatar in the top bar opens the profile from every screen. The player edits the display name there and reads stats and evening history.

**Diagram** :

```text
top bar [avatar + name] -> profile
  display name [edit]   character [empty slot]
  stats per game        evening history (date, players, winner)
```

**How** :

- Stats are computed from stored game results, not counted separately.
- Best score uses the score a game reports, when it reports one.

**Tickets** : [`CORE2`](../../tickets/core/CORE2-build-the-profile.md)
