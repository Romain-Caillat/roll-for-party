# GAME2 · Rebuild Wordle

**State** : to do · After GAME1

**Implements** : [Game modules](../../platform/server/game-modules.md)

**Goal** : One to eight players guess French words side by side in the tavern style, the TV shows everyone's progress, and the ranking feeds the evening.

**Scope** :

- Same rules and variants as party-games: random word, or word master (3+ players, rotating); 6 tries, accents ignored.
- Host settings kept: word length 4-7, rounds, scoring (speed, efficiency, mixed), timer, difficulty.
- Tavern look: parchment tiles, wooden on-screen keyboard on phone, physical keyboard on PC.
- TV view: every grid with colours only (no letters) and the round ranking; total points rank the game.
- Dictionary: Lexique 3.83, CC BY-SA 4.0, credited in the app.

**Done when** : A real game with at least three players, both variants tried, ends with a ranking counted in an evening and shown on the TV.

**Start** : party-games `src/lib/wordle/` (logic, dictionaries) and `GAMES.md`; needs `GAME1`.
