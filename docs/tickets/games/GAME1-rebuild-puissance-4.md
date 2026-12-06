# GAME1 · Rebuild Puissance 4

**State** : in progress · built and tested in dev; to verify in a real evening over NetBird with the TV

**Implements** : [Game modules](../../platform/server/game-modules.md)

**Goal** : Two players play Connect Four on phone or PC in the tavern style, the others watch, the TV shows the grid, and the result feeds the evening.

**Scope** :

- Same rules as party-games: 7x6 grid, gravity, drop preview on hover, random first player, draw when full.
- Tavern look: wooden board, brass and red tokens, drop animation, white outline on the four winning tokens.
- Series of 1, 3 or 5 rounds chosen by the host; the series winner ranks first, a draw is a tie.
- TV view (big grid, both names, whose turn) and spectators on phone; rematch outside evenings only.
- Risk: first module on the contract; contract gaps found here are fixed in the platform, not in the game.

**Done when** : A real series is played over NetBird inside an evening, watched on the TV, and its result counts in the evening ranking.

**Start** : party-games `src/lib/puissance4/game-logic.ts` and `GAMES.md`; needs `CORE1`, `CORE3`, `CORE4`, ART1 (done).
