# Patch 37.2 (Battlegrounds Season 15: Warped Empire) — Simulator Notes

This snapshot upgrades [MCG-NJU/AutoTavern](https://github.com/MCG-NJU/AutoTavern)
(`1.1.0`, Patch 37.0.2, commit `1c2086a`) to **Battlegrounds Patch 37.2
(Season 15: Warped Empire)**. The Python distribution version is `1.2.0.dev0`.

## 1. Card data and build inputs

The source archive includes `crates/taverngym/data/cards.json`, the card table consumed
by the engine. Building or testing TavernGym does not require downloading game data.

The table combines the 3,983 cards from the 37.0.2 parent commit, the
[Blizzard 37.2 patch notes](https://playhearthstone.com/en-us/blog/24316976), Blizzard's
37.2 Battlegrounds card API snapshots (en_US and zh_CN), and card IDs checked against
[HearthSim/hsdata](https://github.com/HearthSim/hsdata/tree/79371753e3) for client
`37.2.0.258741`. It contains 4,286 cards; indices 4,284 and 4,285 in the JSON table
are `BG37_011_G` and `BGFYM_009_G`.

For regeneration, `tools/build_37_2_carddb.py` expects the base table at
`tools/data/cards_37_0_2.json`, the API snapshots at
`tools/data/blz_37_2/{cards_en,cards_zh}.json`, and the patch notes text at
`tools/data/blz_37_2/patch_37_2_en.txt`. Those raw inputs and the client XML are not
distributed with this snapshot. The derived ID map is included at
`tools/data/hsdata_37_2/id_map_37_2.json`.

## 2. Phase 1 Coverage (Implemented & Verified)

### Core 37.2 Engine & Rule Changes
- **Seasonal Defaults (`config.rs`)**:
  - `timewarp_enabled: true` (Minor Timewarp on Turn 6, Major Timewarp on Turn 9).
  - Global Trinkets disabled (`lesser_trinket_turn: 0`, `greater_trinket_turn: 0`); Marin / Buttons / Power of Buttons still offer Trinkets.
  - Global Dark Gifts disabled (`dark_gift_unlock_turn: 0`, `dark_gift_uses: 0`); cards that explicitly grant Dark Gifts still work.
  - `guaranteed_heroes`: `Eternus` (`BG37_DBF_136236`) and `Vanessa the Ringleader` (`BG37_DBF_136099`).
  - `resilient_reduces_cleave: false` (documented configurable flag; see Section 4).
- **New Keyword `Resilient` (`types.rs`, `combat.rs`, `obs.rs`)**:
  - `Kw::RESILIENT` (`1 << 12`) added to `Kw::NAMES` and exposed in observations (`OBS_FLOATS` expanded by 1 bit per minion slot).
  - Replaces `Kw::STEALTH` in `Kw::BONUS` (Bonus Keyword pool = Taunt, Divine Shield, Windfury, Venomous, Reborn, Resilient).
  - Halves attack damage taken **when attacked**, rounded up `(dmg + 1) / 2`. Does **not** reduce damage taken while initiating an attack or non-attack effect damage.
- **New Keyword `Mission` (`types.rs`, `state.rs`, `engine.rs`)**:
  - `Mech::MISSION`, `Minion::{mission_progress, mission_done}`.
  - Tripling resets a completed Mission (`mission_done = false`, `mission_progress = 0`) and carries `max(mission_progress)` if incomplete.
- **Events (`event.rs`, `engine.rs`)**:
  - `Event::BonusKeywordGained` (`ev::BONUS_KEYWORD_GAINED`) emitted from `give_kw` / `give_kw_temp` for Bonus Keywords.
  - `Event::SummonOverflow` (`ev::SUMMON_OVERFLOW`) emitted when `Ctx::summon` overflows a full board.
- **Combat & Deity System Updates (`combat.rs`, `engine.rs`, `flow.rs`)**:
  - **`When you have space in combat`** triggers are deferred until all `Start of Combat` stages finish (`Ctx::in_start_of_combat`).
  - **Cleave + Venomous bug fix**: Adjacent splash targets of a Cleave attack are no longer killed by Venomous.
  - **Deity Rework**: Deities excluded from counting toward Aberration deaths; Deities now awaken at the board position of the most recent Aberration death (`last_aberration_death_pos`); threshold is per-Deity (3 for N'Zoth, 4 for Y'Shaarj / C'Thun / Yogg-Saron).
  - **Hero Lobby Bans (`flow.rs`)**: `Murozond` and `Morchie` unbanned in Aberration lobbies; `Sindragosa` and `Millhouse Manastorm` banned in Pirate lobbies.
  - **Dark Paradox**: Rotated out of the 37.2 minion pool (`Game::paradox == None` when no `BG36_360t*` is in `pools.minion`).
- **`CardId` Widening (`cards.rs`)**:
  - Widened `CardId(pub u32)` (with `COPY = 0x8000_0000`, `INSTANCE_MASK = 0xf000_0000`) to accommodate >4,095 cards cleanly without breaking `0..3982` base card indices.

### Phase 1 Content Scripts
- **Heroes (3)**: `Eternus` (`BG37_DBF_136236` — skips Turn 1 to visit Major Timewarp, locks bought cards until 45 Gold spent), `Vanessa the Ringleader` (`BG37_DBF_136099` — Discover Tier `(1 + minions_bought_turn).min(6)`), reworked `King Mukla` (`TB_BaconShop_HP_038` — gives `Tavern Dish Banana` `BG28_897`).
- **Deity & Aberration Core (2)**: `N'Zoth` Deity (`BGFYM_NZOTH` — `1/1`, Taunt, awakens after 3 friendly non-Deity Aberration deaths, returns to sleep on death), `Growing Ooze` (`BG37_OOZE` — Tier 1 `2/1`, can't be tripled, on discard gives board & Deity `+2/+1` and improves future Growing Oozes by `+2/+1`).
- **Tavern Spells (11)**: All 9 new Tavern spells (`Invocation of Earth/Fire/Air/Water`, `Command the Elements`, `Dragonstorm`, `Goldrinn's Blessing`, `Tumultuous Growth`, `Unholy Ritual`) + 2 changed returning spells (`Echoing Roar`, `Sanctify`).
- **Minions (43)**: All 19 changed returning minions (`Free Travel Winner`, `Mantid Queen`, `Manasaber`, `Monstrous Macaw`, `Shadowdancer`, `Dream Inquisitor`, `Emerald Proto-Whelp`, `Efficient Engineer`, `Nether Drake`, `Ignition Specialist`, `Gentle Djinni`, `Divine Sparkbot`, `Junk Jouster`, `Primitive Painter`, `Peggy Sturdybone`, `Wizened Captain`, `Bloodsnout Warlord`, `Thundering Abomination`, `Catacomb Crasher`) + all 24 changed existing minions (including `Goldrinn, the Great Wolf` permanent `+5/+5` via `PlayerStats::{beast_atk, beast_hp}`, `Sin'dorei Straight Shot` removing all Bonus Keywords, `Hackerfin` repeat per Bonus Keyword, `Tichondrius` improving EOT, `Stone Age Slab` `Activate (0)`, `Rescue Bot` Battlecry+Deathrattle, `Surfing Sylvar` `+2` Atk, `Hooktusk` other Pirates `+2/+2`, `Intrepid Botanist`, `Harbinger Aph'lass`, `Lurking Leviathan`, `Devilish Distractor`, `Aberrant Tentacle` `1/1` no Taunt).
- **Timewarp Pool (28)**: 5 new Minor Timewarp second Hero Powers (`Power of Snake Eyes`, `Power of Clocksworth`, `Power of Buttons`, `Power of Murozond`, `Power of Zerek`) + all 12 changed returning Minor Timewarp cards + all 11 changed returning Major Timewarp cards (including `Timewarped Goldrinn`, `Timewarped Devourer`, `Timewarped Geomancer`, `Timewarped Hyena`, `Timewarped Lubber`, `Timewarped Rewinder`, `Timewarped Saurolisk`, `Timewarped Sensei`, `Timewarped Tipper`, `Timewarped Bandit`, `Timewarped Bloodbinder`, `Timewarped Collector`, `Timewarped Imp-filtrator`, `Timewarped Nalaa`, `Timewarped Nomi`, `Timewarped Painter`, `Timewarped Prismscale`).

## 3. Phase 2 Coverage (Implemented & Verified)

All remaining verifiable Patch 37.2 pool cards are now implemented and enabled in default `ContentMode::Implemented`:

- **Engine Hooks Added for Phase 2**:
  - `Event::ShieldPrevented` (`ev::SHIELD_PREVENTED`) for `Timewarped Hardlight`, and `Event::Discarded.minion: Option<(i32, i32, Kw)>` for `Timewarped Tumor` / `Timewarped Voidpriest`.
  - `HandCard::spell_bonus` + `Ctx::cast_spell_bonus` for per-card stat Tavern spell buffs (`Squirky`), and `flag::TURN_IN_HAND` extended to hand spells (`Timewarped Piggy Bank`, `Timewarped Scroll`).
  - `PlayerStats::{automatons_summoned, damage_taken_total, battlecry_discount_next, tavern_t3_atk, tavern_t3_hp}` + `bonus_of` entries for `Ancestral Automaton`, `Pain Promoter`, and `Timewarped Duke`.
  - `recruit.rs` pricing & shop hooks for `Cut-rate Crewman`, `Future Fighter`, `Timewarped Future Fighter`, `Timewarped Concierge`, `Timewarped Looter`, and per-slot spell prices (`Hostile Haggler`, `Crooked Banker`, `Ruthless Pursuer`).
  - `helpful.rs` hook for `Timewarped Wisdomball`; `engine::timewarp_stat_watchers` hooks for `Timewarped Soldier` and `Timewarped Sergeant`; `BONUS_KWS` / `bonus_keywords` unified with `Kw::BONUS` (Resilient replacing Stealth).
  - `batch.rs` multi-agent interrupt guard: when a controlled seat self-eliminates in Recruit and triggers Mr. Bigglesworth's `Pending::Discover` on another controlled seat in the same `step_game` call, the interrupted seat defers cleanly to the next `observe`.
- **Returning Cards (`content/patch_37_2_returning.rs`)**: All **21** returning non-vanilla minions + returning Tavern spell `Deepwater Clan` (`BG35_149`) + returning Minor Timewarp minion `Timewarped Vaelastrasz` (`BG34_Giant_585`).
- **Brand-New Regular Minions (`content/patch_37_2_minions.rs`)**: All **66 / 66** brand-new regular minions across all tribes + Neutral (including `Scaled Sovereign` `BG37_011` / `BG37_011_G` verified from live `37.2.0.258741` XML; `Hardy Felhound` `BG37_005` is keyword-only `Resilient`).
- **Minor Timewarp Cards (`content/patch_37_2_tw_minor.rs`)**: All **32** brand-new Minor Timewarp cards + returning `Timewarped Scroll` (`BG34_Treasure_610`) -> **98 / 98 (100%)** Minor Timewarp pool coverage.
- **Major Timewarp Cards (`content/patch_37_2_tw_major.rs`)**: All **44** brand-new Major Timewarp cards + returning `Timewarped Summoner` (`BG34_Giant_324` + Spellcraft tokens) -> **107 / 108** Major Timewarp pool coverage (only upstream's intentionally omitted cross-game `Timewarped Thief` `BG34_Treasure_966` is excluded).
- **Live `37.2.0.258741` Client Sync (`tools/build_37_2_carddb.py`)**:
  - Migrated all 301 placeholder IDs across `cards.json` and 17 Rust files to canonical `37.2.0.258741` XML string IDs (`BG37_*`, `BGFYM_009`, `BG36_305`) while preserving exact array indices `0..4283`.
  - Appended `Scaled Sovereign` Golden (`BG37_011_G`, `dbf 134534`, 10/14) and `N'Zoth` Golden (`BGFYM_009_G`, `dbf 135991`, 2/2) at indices `4284..4285`.
  - Removed 3 minions absent from live `37.2.0.258741` `IS_BACON_POOL_MINION` (`BG27_023` Murcules, `BG34_171` Conveyor Construct, `BG34_682` Razorfen Flapper).
  - Synced `Sanguine Champion` (`BG23_017`) to live `+1/+1` (`+2/+2` golden) and restored missing display digits on `Timewarped Whelp Smuggler` (`BG34_Giant_064`) and `Timewarped Rewinder` (`BG34_Giant_300`).

### Card Table Pool Coverage (before lobby filters)
| Pool | Implemented | Total | Intentionally Omitted |
|---|---:|---:|---|
| Regular Minions | **239** | 239 | None (**100%**) |
| Tavern Spells | **74** | 74 | None (**100%**) |
| Minor Timewarp | **98** | 98 | None (**100%**) |
| Major Timewarp | **107** | 108 | `Timewarped Thief` (`BG34_Treasure_966`, cross-game "warband last game", omitted upstream) |

This table counts normal forms in the data. The [generated content report](CONTENT.md)
uses the strict regular-minion pool and counts Timewarp golden forms as well.

## 4. Documented Server-Side Assumptions

All card-level `UNKNOWN` data items (`hsdata` 37.2 XML IDs, `Scaled Sovereign` Golden `BG37_011_G`, `N'Zoth` Deity `BGFYM_009`/`BGFYM_009_G`, `Growing Ooze` `BG36_305`) are now **100% resolved** from `HearthSim/hsdata` `37.2.0.258741` (`commit 79371753e3`). Only server-side runtime rules not shipped in client XML remain documented as explicit assumptions:

1. **New Timewarp `tw_weight` & `tw_min_minions` (`SERVER-SIDE ASSUMPTION`)**: Confirmed absent from `CardDefs.Bacon.xml`; new Timewarp cards default to `tw_weight: 100` and `tw_min_minions: 0` (matching existing TavernGym defaults).
2. **`Resilient` vs. Cleave splash damage (`CONFIGURABLE ASSUMPTION`)**: `RulesConfig::resilient_reduces_cleave` defaults to `false` (only the directly attacked primary target has attack damage halved, per Patch 37.2 wording "when attacked"). Flip to `true` if live client testing confirms Cleave splash counts as being attacked.
3. **`Eternus` Turn 1 `CAST_ON_BUY` Timewarp cards (`SERVER-SIDE ASSUMPTION`)**: On Turn 1, cards bought from Eternus's Major Timewarp enter hand locked until 45 Gold is spent (`hold_in_hand(c, side, hid, 45)`). Cards with `CAST_ON_BUY` are not held since they cast immediately on purchase.
4. **`Mission` multi-copy partial merge (`SERVER-SIDE ASSUMPTION`)**: Patch 37.2 confirms tripling resets a completed Mission and keeps partial progress; when two incomplete copies with different progress triple together, the engine keeps `max(mission_progress)` (conservative standard behavior).

## 5. Python observation contract

- Client `37.2.0.258741`, server patch `37.2`; 245 discrete actions.
- Default: 3,317 numeric features and 124 card indices. V2: 4,137 numeric features
  and 447 card indices.
- `N_CARDS = 4287`, including the empty index 0. Runtime card indices 4,285 and
  4,286 are `BG37_011_G` and `BGFYM_009_G`.
- Dedicated rule and observation regressions are in
  [`patch_37_2.rs`](../crates/taverngym/tests/patch_37_2.rs) and
  [`obs2_37_2.rs`](../crates/taverngym/tests/obs2_37_2.rs).
