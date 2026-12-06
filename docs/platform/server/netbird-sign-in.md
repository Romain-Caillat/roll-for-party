# NetBird sign-in

**State** : provisional · 2026-12-06

**Resolves** : [One account for every game](../../rules/accounts/one-account-for-every-game.md)

**Solution** : Caddy asks nb-gate who the NetBird peer is and passes `X-NB-User`, `X-NB-Name`, `X-NB-Groups` to the server, which finds the account by email or creates it.

**Diagram** :

```text
peer -> Caddy (403 outside 100.64.0.0/10) -> forward_auth nb-gate -> server on 127.0.0.1
```

**How** : Port the logic of `party/app/src/lib/auth/nb-gate.ts`; Caddy overwrites any client-sent `X-NB-*`.

**Limits** : nb-gate down means the app is down. Logout lasts until the next request.

**Tickets** : -
