# AutoTavern 37.2 — Season 15: Warped Empire

This development snapshot (`taverngym 1.2.0.dev0`) updates the upstream AutoTavern
simulator from Battlegrounds patch 37.0.2 to **37.2**, targeting client build
`37.2.0.258741`. It supports offline eight-player solo games, with Python
interfaces for single-seat control, batched simulation, and self-play.

## What's new

- Adds **Resilient**, **Mission**, the revised **Deity** mechanics, and updated
  heroes, minions, Tavern spells, and Timewarp cards.
- Enables Minor Timewarp on turn 6 and Major Timewarp on turn 9 by default.
  Global Trinket and Dark Gift unlocks are disabled; effects that grant them
  still work.
- Ships a card database with **4,286 entries**. The action space remains at
  **245 actions**, but observation sizes have changed: the default observation
  has **3,317 numeric features and 124 card indices**; v2 has **4,137 features
  and 447 card indices**.

## Known limitations and compatibility

- **Missing card effects.** *Timewarped Thief* is omitted because it needs the
  previous game's warband. *Macaw Portrait* is present in the card database but
  its effect is not scripted.
- **Unverified server behavior.** New Timewarp cards use a default offer weight
  of 100 and a minimum-minion threshold of 0. Resilient reduces damage from a
  direct attack, but not Cleave splash by default. Eternus's cast-on-buy cards
  resolve immediately rather than waiting for the 45-Gold unlock. When tripling
  incomplete Missions with different progress, the simulator keeps the highest
  progress rather than adding them together.
- **Older saves and policies.** The 37.2 engine rejects saved states from a
  different card table, including the original TavernBench scenarios. Use
  upstream `v1.0.0` to replay those scenarios; scoring the published answers
  still works. Check older policies against the new observation sizes and card
  vocabulary before reuse.

**Validation:** 900 Rust tests and 46 Python tests passed for this snapshot.
The Windows wheel was also tested by running a complete eight-player game,
restoring a saved state, and stepping a batched v2 environment.

[Detailed patch notes](PATCH_37.2.md) · [Card coverage report](CONTENT.md)
