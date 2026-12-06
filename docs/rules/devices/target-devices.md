# Target devices

**State** : to define

**Question** : Which screen does each kind of game target?

**Options** :

- Party games on the phone, RPG on PC, one responsive web app.
- Everything on PC first, phone later.
- Everything on the phone, RPG included.

**Recommendation** : Party games phone first, RPG PC first (Promptus design rule), in one web app.

**Diagram** :

```text
party evening -> phone (touch)      RPG chapter -> PC (keyboard, mouse, gamepad)
```

**Why** : Layout, controls and PixelLab asset sizes all depend on it.

**Impacts** : Client layout, asset scale, Tauri shell or not.

**Resolved by** : [Web client](../../platform/client/web-client.md)
