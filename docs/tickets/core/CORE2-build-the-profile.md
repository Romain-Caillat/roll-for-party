# CORE2 · Build the profile

**State** : in progress · built and tested in dev; to verify after a real evening

**Implements** : [Profile screen](../../platform/client/profile-screen.md)

**Goal** : A player opens their profile from any screen, changes their display name, and reads their stats and evening history.

**Scope** :

- Display name, defaulting to the NetBird name, editable, shown everywhere.
- Character slot left empty.
- Stats from stored game results: played, won per game, evenings won, best score.
- Evening history: date, players, winner.
- Risk: stats need the game result format of `CORE3`; build them on it, not before.

**Done when** : A player renames themselves and sees the new name in the lobby and a game; after a real evening, their profile shows it in the history and the stats.

**Start** : party-games `src/app/profile/` as functional reference; needs `CORE1`.
