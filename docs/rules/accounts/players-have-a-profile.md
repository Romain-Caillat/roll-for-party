# Players have a profile

**State** : settled · 2026-12-06

**Rule** : Each player has a profile with a display name, a character, stats and the history of their evenings. The display name is what everyone sees, on every screen.

**Diagram** :

```text
NetBird name -> display name (editable) -> lobby | games | TV | rankings
profile: display name | character | stats | evening history
```

**Details** :

- Display name defaults to the NetBird name and can be changed.
- Character: an empty slot until the character style exists.
- Stats: games played, games won per game, evenings won, best score per game when it has one.
- Evening history: date, players, winner.
- No email, password or account settings: NetBird owns identity.

**Why** : The profile is what a player sees of themselves, and what makes evenings worth winning.

**Impacts** : Games report results the stats can use; evenings are stored, not just shown.

**Resolved by** : [Profile screen](../../platform/client/profile-screen.md)
