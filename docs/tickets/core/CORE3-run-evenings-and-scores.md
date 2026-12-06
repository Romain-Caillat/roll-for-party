# CORE3 · Run evenings and scores

**State** : in progress · built and tested in dev; to verify in a real evening with a latecomer

**Implements** : [Evenings and scores](../../platform/server/evenings-and-scores.md)

**Goal** : A host starts an evening, players and the TV join once, every game launched pulls them in, and the TV announces the winner at the end.

**Scope** :

- Evening code, join once, evening room with players, live ranking and games played.
- Launch a game from the evening, with player pick when the game has a maximum.
- Game result format (ranking with ties, free stats) and points by rank.
- Latecomers, host handover, end of evening and winner; evenings stored.
- Risk: the result format is used by every game and the profile; settle it here first.

**Done when** : A real evening of two games with a latecomer ends with the right ranking and winner on the TV, and appears in each player's profile.

**Start** : party-games `src/app/soiree/` and `src/app/api/soiree/` as functional reference; needs `CORE1`.
