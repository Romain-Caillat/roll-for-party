# Game catalog

**State** : settled · 2026-12-06

**Rule** : The platform offers the fourteen party games of party-games and the RPG from Promptus. Some party games get a rework when they are rebuilt.

**Diagram** :

```text
Undercover 3-10        Qui de nous ? 3-12      Blackjack 2-8
Qui me connaît ? 3-8   Politix 2-6             L'Assemblée 5-15
Vote anonyme 3-15      Codenames 4-20          Puissance 4 2
Just One 3-7           Petit Bac 2-12          Wordle FR 1-8
Bombe Party 2-8        Bataille navale 2       RPG (Promptus)
```

**Details** :

- The party-games "JDR / DnD" character sheets are not kept as a game: they are input for the RPG design.
- Which games get a rework, and what it changes, is decided game by game before its rebuild.
- Source of the list: `party/app/src/lib/games.ts` (its `GAMES.md` lists only seven).

**Why** : Everything played today stays playable after the switch.

**Impacts** : Fifteen modules, rebuilt one at a time with no deadline: there are no users yet.

**Resolved by** : [Game modules](../../platform/server/game-modules.md)
