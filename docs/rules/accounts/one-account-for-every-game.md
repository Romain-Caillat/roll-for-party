# One account for every game

**State** : provisional · 2026-12-06

**Rule** : A guest who reaches the app over NetBird is signed in, with the same account in every game. There is no sign-up screen.

**Diagram** :

```text
NetBird peer -> nb-gate (IP -> user) -> account found by email, or created
```

**Details** :

- party-games already works this way (since 2026-12-05); it has no real users, so no account is migrated.
- Promptus accounts, if any, merge into the same table by email.

**Why** : Guests already proved who they are to NetBird; asking again adds friction and a second secret.

**Impacts** : Accounts start empty; the last party-games dump is kept, not imported.

**Resolved by** : [NetBird sign-in](../../platform/server/netbird-sign-in.md)
