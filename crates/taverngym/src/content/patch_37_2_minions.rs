//! Patch 37.2 (Season 15: Warped Empire) — Brand-new regular Tavern minions (all 66).
//!
//! - `Scaled Sovereign` (`BG37_011` / `BG37_011_G`, dbf 134533 / 134534) verified from official
//!   `HearthSim/hsdata` Patch `37.2.0.258741` (`CardDefs.Bacon.xml`).
//! - `Hardy Felhound` (`BG37_005`, 1/4 Resilient) is a keyword-only minion automatically
//!   recognized by `script::implemented`.

use super::*;

const INVOCATIONS: [&str; 4] = [
    "BG37_891", // Invocation of Earth
    "BG37_892", // Invocation of Fire
    "BG37_893", // Invocation of Air
    "BG37_890", // Invocation of Water
];
const COMMAND_ELEMENTS: &str = "BG37_894";
const UNHOLY_RITUAL: &str = "BG37_900";
const GOLDRINN_BLESSING: &str = "BG37_320";
const DRAGONSTORM: &str = "BG37_311";
const GROWING_OOZE: &str = "BG36_305";
const ECHOING_ROAR: &str = "BG28_814";
const SANCTIFY: &str = "BG33_817";
const BANANA: &str = "BG28_897";
const BIG_BRANN_PLAY: &str = "BGS_Treasures_030";
const ELEMENTAL_OF_SURPRISE: &str = "BG26_175";
const AUTOMATON: &str = "BG_TTN_401";
const MONKEY: &str = "BG37_330t";
const MONKEY_G: &str = "BG37_330_Gt";
const TENTACLE: &str = "BGFYM_002t";

fn buff_all(c: &mut Ctx, side: Side, a: i32, h: i32) {
    for t in c.friendly(side) {
        c.buff(t, a, h);
    }
}

fn buff_race(c: &mut Ctx, side: Side, race: Races, a: i32, h: i32) {
    for t in c.friendly_where(side, |m| m.is(race)) {
        c.buff(t, a, h);
    }
}

fn give_random_bonus_temp(c: &mut Ctx, eid: EntityId, count: usize) {
    for _ in 0..count {
        let Some(has) = c.find_any(eid).map(|m| m.kw) else {
            return;
        };
        let missing: Vec<Kw> = Kw::BONUS.into_iter().filter(|k| !has.has(*k)).collect();
        if let Some(&k) = c.g.rng.pick(&missing) {
            c.give_kw_temp(eid, k);
        }
    }
}

/// Increment a minion's `mission_progress` by `delta` (both on the active board and on the
/// persistent warband copy when in combat). Returns `true` on the exact step that completes
/// the Mission (`progress >= goal` while `!mission_done`).
pub(super) fn advance_mission(
    c: &mut Ctx,
    side: Side,
    eid: EntityId,
    delta: i32,
    goal: i32,
) -> bool {
    if delta <= 0 {
        return false;
    }
    let Some(m) = c.minion_mut(eid) else {
        return false;
    };
    if m.mission_done {
        return false;
    }
    m.mission_progress = m.mission_progress.saturating_add(delta);
    let completed = m.mission_progress >= goal;
    if completed {
        m.mission_done = true;
    }
    let (prog, done) = (m.mission_progress, m.mission_done);
    if c.combat
        && let Some(p) = c.owner[side]
        && let Some(pm) = c.g.players[p].board.iter_mut().find(|x| x.eid == eid)
    {
        pm.mission_progress = prog;
        pm.mission_done = done;
    }
    completed
}

/// Complete a one-shot Mission immediately (for condition-based Missions like Patron Gatherer /
/// Ambitious Cannoneer). Returns `true` if not already completed.
fn complete_mission(c: &mut Ctx, side: Side, eid: EntityId) -> bool {
    let Some(m) = c.minion_mut(eid) else {
        return false;
    };
    if m.mission_done {
        return false;
    }
    m.mission_done = true;
    if c.combat
        && let Some(p) = c.owner[side]
        && let Some(pm) = c.g.players[p].board.iter_mut().find(|x| x.eid == eid)
    {
        pm.mission_done = true;
    }
    true
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        // =====================================================================
        // Neutral (4)
        // =====================================================================
        // Patron Gatherer (T1 2/3): Mission: Fill your warband to give your minions +2/+1 (+4/+2) permanently.
        (
            "BG37_400",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Summoned { side, .. } = *e
                        && side == me.side
                        && c.boards[me.side].len() >= c.g.cfg.board_size
                        && complete_mission(c, me.side, me.eid)
                    {
                        for t in c.friendly(me.side) {
                            c.buff_perm(me.side, t, 2 * me.g(), me.g());
                        }
                    }
                }),
                listens: ev::SUMMONED,
                ..E
            },
        ),
        // Obsessive Artisan (T2 4/4): Mission: Buy 5 cards to Discover 1 (2) Tier 4 minion(s). (5 left!)
        (
            "BG37_001",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Bought { side, .. } if *side == me.side)
                        && advance_mission(c, me.side, me.eid, 1, 5)
                    {
                        for _ in 0..me.g() {
                            c.discover_minion(me.side, me.card, 3, |d| d.tier == 4);
                        }
                    }
                }),
                listens: ev::BOUGHT,
                shown: Some(|_, sh| {
                    let left = sh.minion.map_or(5, |m| {
                        if m.mission_done {
                            0
                        } else {
                            (5 - m.mission_progress).max(0)
                        }
                    });
                    vec![5, 4, left]
                }),
                ..E
            },
        ),
        // Temple Keeper (T4 3/5): Activate (0): Give another minion 2 (4) random Bonus Keywords until next turn.
        (
            "BG37_312",
            Script {
                activate: Some((0, TargetSpec::FriendlyOther, |c, me, t| {
                    if t != 0 {
                        give_random_bonus_temp(c, t, (2 * me.g()) as usize);
                    }
                })),
                ..E
            },
        ),
        // Eclectic Musician (T5 6/6): At the end of your turn, give a friendly minion of each type
        // +3/+3 (+6/+6) and improve this.
        (
            "BG37_318",
            Script {
                end_of_turn: Some(|c, me| {
                    let step = 3 * me.g();
                    let bonus = step.saturating_add(c.minion(me.eid).map_or(0, |m| m.counter));
                    for (t, _) in one_minion_per_type(c, me.side, |_| true) {
                        c.buff(t, bonus, bonus);
                    }
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = m.counter.saturating_add(step);
                    }
                }),
                shown: Some(|_, sh| {
                    let v = (3 * sh.g()).saturating_add(sh.counter());
                    vec![v, v]
                }),
                flags: flag::IMPROVES,
                ..E
            },
        ),
        // =====================================================================
        // Beasts (9)
        // =====================================================================
        // Young Mukla (T2 1/1): Battlecry: Get 2 (4) Tavern Dish Bananas.
        (
            "BG37_325",
            Script {
                battlecry: Some(|c, me, _| give_n(c, me.side, BANANA, (2 * me.g()) as usize)),
                ..E
            },
        ),
        // Flying Monkey (T3 4/4): Deathrattle: Get 2 (4) Tavern Dish Bananas.
        (
            "BG37_326",
            Script {
                deathrattle: Some(|c, me| give_n(c, me.side, BANANA, (2 * me.g()) as usize)),
                ..E
            },
        ),
        // Great Wolf Cub (T3 4/5): Battlecry: Get 1 (2) Goldrinn's Blessing(s).
        (
            "BG37_322",
            Script {
                battlecry: Some(|c, me, _| give_n(c, me.side, GOLDRINN_BLESSING, me.g() as usize)),
                ..E
            },
        ),
        // Cunning Chameleon (T4 9/3): Activate (2): Discover 1 (2) Deathrattle minion(s). Copy its
        // Deathrattle(s) until next turn.
        (
            "BG37_321",
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    c.set_card_data(me.side, db().normal_of(me.card), me.eid as i32);
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        c.discover_minion(me.side, me.card, 3, |d| {
                            d.tier <= tier && d.mech.has(Mech::DEATHRATTLE)
                        });
                    }
                })),
                discover_pick: Some(|c, side, source, item| {
                    let eid = c.card_data(side, db().normal_of(source)) as EntityId;
                    let card = item.card();
                    if let Some(m) = c.minion_mut(eid) {
                        m.gained_dr.push(card);
                        m.counter = 1; // mark temporary Deathrattle copied for this turn
                        return None;
                    }
                    Some(item)
                }),
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid)
                        && m.counter > 0
                    {
                        m.gained_dr.clear();
                        m.counter = 0;
                    }
                }),
                ..E
            },
        ),
        // Great Direwolf (T4 6/6): Rally: Get 1 (2) Goldrinn's Blessing(s).
        (
            "BG37_327",
            Script {
                rally: Some(|c, me, _| give_n(c, me.side, GOLDRINN_BLESSING, me.g() as usize)),
                ..E
            },
        ),
        // U'cha the Mighty (T4 4/4): Deathrattle: Summon a 2/2 (4/4) Monkey.
        // (Improved by each Tavern spell you've cast this game!)
        (
            "BG37_330",
            Script {
                deathrattle: Some(|c, me| {
                    let cast = c
                        .player_ref(me.side)
                        .map_or(0, |p| p.stats.tavern_spells_cast);
                    let sz = 2i32.saturating_mul(me.g()).saturating_mul(1 + cast);
                    let mut mk =
                        c.new_minion(me.side, cid(if me.golden { MONKEY_G } else { MONKEY }));
                    mk.set_base_stats(sz, sz);
                    c.summon(me.side, me.pos, mk);
                }),
                shown: Some(|c, sh| {
                    let cast = c
                        .player_ref(sh.side)
                        .map_or(0, |p| p.stats.tavern_spells_cast);
                    let sz = 2i32.saturating_mul(sh.g()).saturating_mul(1 + cast);
                    vec![sz, sz]
                }),
                ..E
            },
        ),
        // Ribbiting Magician (T5 4/8): Avenge (4): Your Tavern spells give an extra +1/+2 (+2/+4) this game.
        (
            "BG37_323",
            Script {
                avenge: Some((4, 4, |c, me| {
                    c.bump_player_stat(me.side, |st| {
                        st.spell_atk = st.spell_atk.saturating_add(me.g());
                        st.spell_hp = st.spell_hp.saturating_add(2 * me.g());
                    });
                })),
                ..E
            },
        ),
        // Loti, Devilsaur Form (T5 10/10): Mission: Once this deals 60 damage, get 1 (2) random Tier 7 minion(s). (60 left!)
        (
            "BG37_324",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Damaged { amount, source, .. } = *e
                        && source == me.eid
                        && amount > 0
                        && advance_mission(c, me.side, me.eid, amount, 60)
                    {
                        for _ in 0..me.g() {
                            if let Some(m) = c.random_minion(|d| d.pools.tier7) {
                                c.give_card(me.side, m);
                            }
                        }
                    }
                }),
                listens: ev::DAMAGED,
                shown: Some(|_, sh| {
                    let left = sh.minion.map_or(60, |m| {
                        if m.mission_done {
                            0
                        } else {
                            (60 - m.mission_progress).max(0)
                        }
                    });
                    vec![60, 7, left]
                }),
                ..E
            },
        ),
        // Elder Moonbeast (T6 9/9): Whenever you cast a spell on this, give your Beasts +2/+2 (+4/+4)
        // this game (wherever they are).
        (
            "BG37_328",
            Script {
                on_event: Some(|c, me, e| {
                    if aimed_at_me(c, me, e) {
                        let v = 2 * me.g();
                        c.bump_player_stat(me.side, |st| {
                            st.beast_atk = st.beast_atk.saturating_add(v);
                            st.beast_hp = st.beast_hp.saturating_add(v);
                        });
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // =====================================================================
        // Demons (3 scripted + Hardy Felhound keyword-only Resilient)
        // =====================================================================
        // Imp-erial (T3 4/6): Taunt, Resilient. Mission: Once this is attacked 5 times, get 1 (2)
        // random Golden Demon(s). (5 left!)
        (
            "BG37_008",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Attacks { defender, .. } = *e
                        && defender == me.eid
                        && advance_mission(c, me.side, me.eid, 1, 5)
                    {
                        let tier = c.tier(me.side);
                        for _ in 0..me.g() {
                            if let Some(m) = c.random_minion(|d| {
                                d.races.intersects(Races::DEMON)
                                    && d.tier <= tier
                                    && d.golden.is_some()
                            }) {
                                c.give_card(me.side, db().golden_of(m));
                            }
                        }
                    }
                }),
                listens: ev::ATTACKS,
                shown: Some(|_, sh| {
                    let left = sh.minion.map_or(5, |m| {
                        if m.mission_done {
                            0
                        } else {
                            (5 - m.mission_progress).max(0)
                        }
                    });
                    vec![5, left]
                }),
                ..E
            },
        ),
        // Pain Promoter (T4 6/3): Has +1/+2 (+2/+4) for each damage your hero has taken this game
        // (wherever this is) (`engine::bonus_of`).
        ("BG37_007", E),
        // Nonchalant Napper (T5 6/5): Resilient. Whenever this is attacked, get 1 (2) random Tavern spell(s).
        (
            "BG37_006",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Attacks { defender, .. } = *e
                        && defender == me.eid
                    {
                        let tier = c.tier(me.side);
                        for _ in 0..me.g() {
                            if let Some(s) = c.random_spell(|d| d.tier <= tier) {
                                c.give_card(me.side, s);
                            }
                        }
                    }
                }),
                listens: ev::ATTACKS,
                ..E
            },
        ),
        // =====================================================================
        // Dragons (4 of 4)
        // =====================================================================
        // Scaled Sovereign (T6 5/7): Activate (2): Cast Dragonstorm (twice).
        // After you play a Dragon, refresh this.
        (
            "BG37_011",
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    for _ in 0..me.g() {
                        c.cast_spell(me.side, cid(DRAGONSTORM), 0, 0, 0);
                    }
                })),
                on_event: Some(|c, me, e| {
                    if let Event::Played { side, played, .. } = e
                        && *side == me.side
                        && played.source != me.eid
                        && played.races.intersects(Races::DRAGON)
                        && let Some(m) = c.minion_mut(me.eid)
                    {
                        m.activations = 0;
                    }
                }),
                listens: ev::PLAYED,
                ..E
            },
        ),
        // Future Fighter (T2 2/2): At the end of your turn, reduce the cost of the next 1 (2)
        // Battlecry minion(s) you buy by (1).
        (
            "BG37_009",
            Script {
                end_of_turn: Some(|c, me| {
                    c.bump_player_stat(me.side, |st| {
                        st.battlecry_discount_next =
                            st.battlecry_discount_next.saturating_add(me.g());
                    });
                }),
                ..E
            },
        ),
        // Timeless Mount (T4 4/6): Deathrattle and Rally: Get 1 (2) Echoing Roar(s).
        (
            "BG37_304",
            Script {
                deathrattle: Some(|c, me| give_n(c, me.side, ECHOING_ROAR, me.g() as usize)),
                rally: Some(|c, me, _| give_n(c, me.side, ECHOING_ROAR, me.g() as usize)),
                ..E
            },
        ),
        // Twilight Traverser (T4 3/5): At the end of your turn, get 1 (2) random Chromadrake(s).
        (
            "BG37_012",
            Script {
                end_of_turn: Some(|c, me| give_random_of(c, me.side, &CHROMADRAKES, me.g())),
                ..E
            },
        ),
        // =====================================================================
        // Elementals (8)
        // =====================================================================
        // Tsunami Surfer (T3 3/3): At the end of your turn, get 1 (2) random Elemental Invocation(s).
        (
            "BG37_015",
            Script {
                end_of_turn: Some(|c, me| give_random_of(c, me.side, &INVOCATIONS, me.g())),
                ..E
            },
        ),
        // Driftaway Djinni (T3 6/5): Whenever a friendly minion gains a Bonus Keyword, gain +3/+4 (twice).
        (
            "BG37_887",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::BonusKeywordGained { side, .. } if *side == me.side) {
                        for _ in 0..me.g() {
                            c.buff(me.eid, 3, 4);
                        }
                    }
                }),
                listens: ev::BONUS_KEYWORD_GAINED,
                ..E
            },
        ),
        // Effusive Dancer (T4 4/4): Battlecry and Deathrattle: Get 1 (2) random Elemental Invocation(s).
        (
            "BG37_016",
            Script {
                battlecry: Some(|c, me, _| give_random_of(c, me.side, &INVOCATIONS, me.g())),
                deathrattle: Some(|c, me| give_random_of(c, me.side, &INVOCATIONS, me.g())),
                ..E
            },
        ),
        // Crafty Cookfire (T4 7/7): Mission: Once friendly minions gain Bonus Keywords 8 times,
        // get 1 (2) Elemental(s) of Surprise. (8 left!)
        (
            "BG37_886",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::BonusKeywordGained { side, .. } if *side == me.side)
                        && advance_mission(c, me.side, me.eid, 1, 8)
                    {
                        give_n(c, me.side, ELEMENTAL_OF_SURPRISE, me.g() as usize);
                    }
                }),
                listens: ev::BONUS_KEYWORD_GAINED,
                shown: Some(|_, sh| {
                    let left = sh.minion.map_or(8, |m| {
                        if m.mission_done {
                            0
                        } else {
                            (8 - m.mission_progress).max(0)
                        }
                    });
                    vec![8, left]
                }),
                ..E
            },
        ),
        // Thunder Knight (T5 5/5): When you sell this, get 1 (2) Command the Elements.
        (
            "BG37_013",
            Script {
                on_sell: Some(|c, me| give_n(c, me.side, COMMAND_ELEMENTS, me.g() as usize)),
                ..E
            },
        ),
        // Wave Watcher (T5 4/8): At the end of your turn, give your Elementals +3/+3 (twice).
        // Repeat for each different Bonus Keyword in your warband.
        (
            "BG37_883",
            Script {
                end_of_turn: Some(|c, me| {
                    let reps = (1 + distinct_bonus_keywords(c, me.side)) * me.g();
                    for _ in 0..reps {
                        buff_race(c, me.side, Races::ELEMENTAL, 3, 3);
                    }
                }),
                ..E
            },
        ),
        // Land Upheaver (T6 8/3): Deathrattle: Give your Elementals +2/+2 (twice).
        // (Improved by each Elemental you played this game!)
        (
            "BG37_014",
            Script {
                deathrattle: Some(|c, me| {
                    let played = c
                        .player_ref(me.side)
                        .map_or(0, |p| p.stats.elementals_played);
                    let v = 2i32.saturating_mul(1 + played);
                    for _ in 0..me.g() {
                        buff_race(c, me.side, Races::ELEMENTAL, v, v);
                    }
                }),
                shown: Some(|c, sh| {
                    let played = c
                        .player_ref(sh.side)
                        .map_or(0, |p| p.stats.elementals_played);
                    let v = 2i32.saturating_mul(1 + played);
                    vec![v, v]
                }),
                ..E
            },
        ),
        // Desert Duelist (T6 6/6): Whenever a friendly minion gains a Bonus Keyword, give your
        // minions +6/+6 (twice).
        (
            "BG37_888",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::BonusKeywordGained { side, .. } if *side == me.side) {
                        for _ in 0..me.g() {
                            buff_all(c, me.side, 6, 6);
                        }
                    }
                }),
                listens: ev::BONUS_KEYWORD_GAINED,
                ..E
            },
        ),
        // =====================================================================
        // Mechs (6)
        // =====================================================================
        // Prototype Builder (T3 1/1): Once you have space each combat, summon a (Golden) Ancestral
        // Automaton. Give it this minion's Bonus Keywords.
        (
            "BG37_018",
            Script {
                start_of_combat: Some(|c, me| {
                    let kw = c.minion(me.eid).map_or(Kw::NONE, |m| m.kw);
                    let auto_card = if me.golden {
                        db().golden_of(cid(AUTOMATON))
                    } else {
                        cid(AUTOMATON)
                    };
                    let mut auto = c.new_minion(me.side, auto_card);
                    for k in Kw::BONUS {
                        if kw.has(k) {
                            auto.give(k);
                        }
                    }
                    c.cs[me.side]
                        .waiting
                        .push(crate::engine::SpaceReq::Minion(auto));
                }),
                ..E
            },
        ),
        // Bot Launcher (T3 3/1): Divine Shield. Mission: Once 5 friendly minions lose Divine Shield,
        // get 2 (4) random Magnetic Mechs. (5 left!)
        (
            "BG37_180",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::ShieldLost { side, .. } if *side == me.side)
                        && advance_mission(c, me.side, me.eid, 1, 5)
                    {
                        let tier = c.tier(me.side);
                        for _ in 0..(2 * me.g()) {
                            if let Some(m) = c.random_minion(|d| {
                                d.races.intersects(Races::MECH)
                                    && d.kw.has(Kw::MAGNETIC)
                                    && d.tier <= tier
                            }) {
                                c.give_card(me.side, m);
                            }
                        }
                    }
                }),
                listens: ev::SHIELD_LOST,
                shown: Some(|_, sh| {
                    let left = sh.minion.map_or(5, |m| {
                        if m.mission_done {
                            0
                        } else {
                            (5 - m.mission_progress).max(0)
                        }
                    });
                    vec![5, left]
                }),
                ..E
            },
        ),
        // Hammer Hero (T4 4/4): After a friendly minion loses Divine Shield, give your minions
        // +1/+1 (+2/+2). After you Magnetize, improve this.
        (
            "BG37_019",
            Script {
                on_event: Some(|c, me, e| match *e {
                    Event::ShieldLost { side, .. } if side == me.side => {
                        let k = me
                            .g()
                            .saturating_add(c.minion(me.eid).map_or(0, |m| m.counter));
                        buff_all(c, me.side, k, k);
                    }
                    Event::Magnetized { side, .. } if side == me.side => {
                        c.counter_perm(me.side, me.eid, me.g());
                    }
                    _ => {}
                }),
                listens: ev::SHIELD_LOST | ev::MAGNETIZED,
                shown: Some(|_, sh| {
                    let k = sh.g().saturating_add(sh.counter());
                    vec![k, k]
                }),
                flags: flag::IMPROVES,
                ..E
            },
        ),
        // Defense Mechanism (T5 3/10): Taunt. Whenever this is attacked, give 1 (2) different
        // friendly minion(s) Divine Shield.
        (
            "BG37_182",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Attacks { defender, .. } = *e
                        && defender == me.eid
                    {
                        for _ in 0..me.g() {
                            let cands = c.friendly_where(me.side, |m| {
                                m.eid != me.eid && !m.has(Kw::DIVINE_SHIELD)
                            });
                            if let Some(&t) = c.g.rng.pick(&cands) {
                                c.give_kw(t, Kw::DIVINE_SHIELD);
                            }
                        }
                    }
                }),
                listens: ev::ATTACKS,
                ..E
            },
        ),
        // Surging Sanctifier (T6 4/8): After you cast a spell on this, cast Sanctify (twice).
        (
            "BG37_173",
            Script {
                on_event: Some(|c, me, e| {
                    if aimed_at_me(c, me, e) {
                        let s = cid(SANCTIFY);
                        for _ in 0..me.g() {
                            c.you_cast(me.side, s, 0, 0, 0);
                        }
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // Light Generator (T6 6/6): After a friendly minion loses Divine Shield, your Tavern spells
        // give an extra +1 (+2) Attack this game.
        (
            "BG37_178",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::ShieldLost { side, .. } if *side == me.side) {
                        c.bump_player_stat(me.side, |st| {
                            st.spell_atk = st.spell_atk.saturating_add(me.g());
                        });
                    }
                }),
                listens: ev::SHIELD_LOST,
                ..E
            },
        ),
        // =====================================================================
        // Murlocs (5)
        // =====================================================================
        // Greymist Infiltrator (T3 4/6): Mission: Once this takes 20 damage, get 1 (2) Big Brann Play(s). (20 left!)
        (
            "BG37_863",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Damaged {
                        side, eid, amount, ..
                    } = *e
                        && side == me.side
                        && eid == me.eid
                        && amount > 0
                        && advance_mission(c, me.side, me.eid, amount, 20)
                    {
                        give_n(c, me.side, BIG_BRANN_PLAY, me.g() as usize);
                    }
                }),
                listens: ev::DAMAGED,
                shown: Some(|_, sh| {
                    let left = sh.minion.map_or(20, |m| {
                        if m.mission_done {
                            0
                        } else {
                            (20 - m.mission_progress).max(0)
                        }
                    });
                    vec![20, left]
                }),
                ..E
            },
        ),
        // Squirky (T3 4/3): Activate (0): Choose a Tavern spell in your hand that gives stats.
        // It gives an extra +3/+3 (+6/+6).
        (
            "BG37_862",
            Script {
                activate: Some((0, TargetSpec::Hand, |c, me, t| {
                    let Some(p) = c.owner[me.side] else { return };
                    let bonus = 3 * me.g();
                    if let Some(h) = c.g.players[p]
                        .hand
                        .iter_mut()
                        .find(|h| h.hid == t && is_stat_tavern_spell(h.item.card()))
                    {
                        h.spell_bonus = h.spell_bonus.saturating_add(bonus);
                    }
                })),
                ..E
            },
        ),
        // Ambitious Recruit (T4 6/6): Battlecry: Give a minion in your hand +6/+6 (+12/+12).
        // (Improved by Tavern spells you've cast this turn!)
        (
            "BG37_864",
            Script {
                battlecry: Some(|c, me, _| {
                    let cast = c
                        .player_ref(me.side)
                        .map_or(0, |p| p.stats.tavern_spells_cast_turn);
                    let v = 6i32.saturating_mul(me.g()).saturating_mul(1 + cast);
                    let hand: Vec<EntityId> =
                        c.hand_minions(me.side).into_iter().map(|x| x.0).collect();
                    if let Some(&hid) = c.g.rng.pick(&hand) {
                        c.buff(hid, v, v);
                    }
                }),
                shown: Some(|c, sh| {
                    let cast = c
                        .player_ref(sh.side)
                        .map_or(0, |p| p.stats.tavern_spells_cast_turn);
                    let v = 6i32.saturating_mul(sh.g()).saturating_mul(1 + cast);
                    vec![v, v]
                }),
                ..E
            },
        ),
        // Bloodfin Scholar (T5 6/8): At the end of your turn, cast a copy of the left-most Tavern
        // spell in your hand (twice) (targets this if possible).
        (
            "BG37_023",
            Script {
                end_of_turn: Some(|c, me| {
                    let found = c.player_ref(me.side).and_then(|p| {
                        p.hand.iter().find_map(|h| match h.item {
                            Item::Spell { card, data } if is_tavern_spell(card) => {
                                Some((card, data, h.spell_bonus))
                            }
                            _ => None,
                        })
                    });
                    if let Some((card, data, bonus)) = found {
                        let prev_bonus = c.cast_spell_bonus;
                        c.cast_spell_bonus = bonus;
                        for _ in 0..me.g() {
                            c.you_cast(me.side, card, data, me.eid, 0);
                        }
                        c.cast_spell_bonus = prev_bonus;
                    }
                }),
                ..E
            },
        ),
        // Gorloc Gardener (T5 4/6): After you play 3 minions, get 1 (2) random Tier 3 Tavern spell(s). (3 left!)
        (
            "BG37_022",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Played { side, played, .. } = *e
                        && side == me.side
                        && played.source != me.eid
                    {
                        let triggered = if let Some(m) = c.minion_mut(me.eid) {
                            m.counter += 1;
                            if m.counter >= 3 {
                                m.counter = 0;
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        if triggered {
                            for _ in 0..me.g() {
                                if let Some(s) = c.random_spell(|d| d.tier == 3) {
                                    c.give_card(me.side, s);
                                }
                            }
                        }
                    }
                }),
                listens: ev::PLAYED,
                shown: Some(|_, sh| vec![3, 3, (3 - sh.counter()).max(0)]),
                ..E
            },
        ),
        // =====================================================================
        // Pirates (6)
        // =====================================================================
        // Cut-rate Crewman (T1 2/2): Taunt. This costs (2) (`recruit::slot_price`).
        ("BG37_238", E),
        // Ambitious Cannoneer (T2 1/7): Mission: End your turn with this at 7 Attack or higher to
        // increase your maximum Gold by 1 (2).
        (
            "BG37_314",
            Script {
                end_of_turn: Some(|c, me| {
                    if c.minion(me.eid).is_some_and(|m| m.atk >= 7)
                        && complete_mission(c, me.side, me.eid)
                    {
                        c.add_max_gold(me.side, me.g());
                    }
                }),
                ..E
            },
        ),
        // Hostile Haggler (T2 3/4): At the start of your turn, reduce the cost of two random cards
        // in the Tavern by (1) ((2)).
        (
            "BG37_031",
            Script {
                start_of_turn: Some(|c, me| {
                    let Some(p) = c.owner[me.side] else { return };
                    let n = c.g.players[p].shop.len();
                    let picks = c.g.rng.sample_indices(n, 2);
                    for i in picks {
                        let cur = c.g.slot_price(p, i).map_or(0, |x| x.0);
                        c.g.players[p].shop[i].price = Some((cur - me.g()).max(0));
                    }
                }),
                ..E
            },
        ),
        // Ruthless Pursuer (T3 4/3): When you sell this, Refresh the Tavern with 2 (4) extra
        // Bounties that cost (1).
        (
            "BG37_232",
            Script {
                on_sell: Some(|c, me| {
                    c.refresh_shop_ex(me.side, false);
                    let Some(p) = c.owner[me.side] else { return };
                    for _ in 0..(2 * me.g()) {
                        if !c.shop_make_room(me.side) {
                            break;
                        }
                        let bcard = cid(BOUNTIES[c.g.rng.below(BOUNTIES.len())]);
                        let sid = c.g.alloc_eid();
                        let mut slot = crate::state::ShopSlot::new(sid, Item::spell(bcard));
                        slot.price = Some(1);
                        c.g.players[p].shop.push(slot);
                    }
                }),
                ..E
            },
        ),
        // Crooked Banker (T4 5/6): Activate (1): Reduce the cost of cards in the Tavern by (1) ((2)).
        (
            "BG37_231",
            Script {
                activate: Some((1, TargetSpec::None, |c, me, _| {
                    let Some(p) = c.owner[me.side] else { return };
                    let n = c.g.players[p].shop.len();
                    for i in 0..n {
                        let cur = c.g.slot_price(p, i).map_or(0, |x| x.0);
                        c.g.players[p].shop[i].price = Some((cur - me.g()).max(0));
                    }
                })),
                ..E
            },
        ),
        // Freedom Fighter (T5 6/6): Whenever you buy a card that costs (2) or less, give your
        // Pirates +4/+4 (twice).
        (
            "BG37_033",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Bought { side, price, .. } = *e
                        && side == me.side
                        && price <= 2
                    {
                        for _ in 0..me.g() {
                            buff_race(c, me.side, Races::PIRATE, 4, 4);
                        }
                    }
                }),
                listens: ev::BOUGHT,
                ..E
            },
        ),
        // =====================================================================
        // Quilboar (4)
        // =====================================================================
        // Tenacious Thorn-witch (T3 3/3): Mission: Once 8 spells are cast on this, your Blood Gems
        // give an extra +2/+3 (+4/+6) this game. (8 left!)
        (
            "BG37_037",
            Script {
                on_event: Some(|c, me, e| {
                    if aimed_at_me(c, me, e) && advance_mission(c, me.side, me.eid, 1, 8) {
                        gem_bonus(c, me.side, 2 * me.g(), 3 * me.g());
                    }
                }),
                listens: ev::SPELL_CAST,
                shown: Some(|_, sh| {
                    let left = sh.minion.map_or(8, |m| {
                        if m.mission_done {
                            0
                        } else {
                            (8 - m.mission_progress).max(0)
                        }
                    });
                    vec![8, 2 * sh.g(), 3 * sh.g(), left]
                }),
                ..E
            },
        ),
        // Brutal Bristlethorn (T4 4/7): After you spend 5 Gold, gain 1 (2) random Bonus Keyword(s)
        // until next turn. (5 left!)
        (
            "BG37_038",
            Script {
                on_event: Some(|c, me, e| {
                    gold_counter(c, me, e, 5, |c, me| {
                        give_random_bonus_temp(c, me.eid, me.g() as usize);
                    });
                }),
                listens: ev::GOLD_SPENT,
                shown: Some(|_, sh| vec![5, (5 - sh.counter()).max(0)]),
                ..E
            },
        ),
        // Dauntless Adventurer (T5 4/4): Battlecry: This plays 2 (4) Blood Gems on a friendly
        // Quilboar. (Improved by each different Bonus Keyword in your warband!)
        (
            "BG37_035",
            Script {
                battlecry_target: TargetSpec::FriendlyRace(Races::QUILBOAR),
                battlecry: Some(|c, me, t| {
                    let target = if t != 0 {
                        t
                    } else {
                        let cands = c.friendly_where(me.side, |m| m.is(Races::QUILBOAR));
                        match c.g.rng.pick(&cands) {
                            Some(&e) => e,
                            None => return,
                        }
                    };
                    let n = 2 * me.g() * (1 + distinct_bonus_keywords(c, me.side));
                    gems_on(c, me.side, target, n);
                }),
                shown: Some(|c, sh| {
                    let n = 2 * sh.g() * (1 + distinct_bonus_keywords(c, sh.side));
                    vec![n]
                }),
                ..E
            },
        ),
        // Voidtouched Geopriestess (T5 5/7): Whenever a friendly minion gains a Bonus Keyword,
        // this plays 2 (4) Blood Gems on all your minions.
        (
            "BG37_034",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::BonusKeywordGained { side, .. } if *side == me.side) {
                        for t in c.friendly(me.side) {
                            gems_on(c, me.side, t, 2 * me.g());
                        }
                    }
                }),
                listens: ev::BONUS_KEYWORD_GAINED,
                ..E
            },
        ),
        // =====================================================================
        // Undead (7)
        // =====================================================================
        // Patrolling Gargoyle (T2 3/3): Battlecry: Get 1 (2) Unholy Ritual(s).
        (
            "BG37_041",
            Script {
                battlecry: Some(|c, me, _| give_n(c, me.side, UNHOLY_RITUAL, me.g() as usize)),
                ..E
            },
        ),
        // Crypt Crawler (T3 5/6): Mission: Once 18 friendly minions die, your Undead have +10 (+20)
        // Attack this game, wherever they are. (18 left!)
        (
            "BG37_042",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Died { side, .. } if *side == me.side)
                        && advance_mission(c, me.side, me.eid, 1, 18)
                    {
                        c.bump_player_stat(me.side, |st| {
                            st.undead_atk = st.undead_atk.saturating_add(10 * me.g());
                        });
                    }
                }),
                listens: ev::DIED,
                shown: Some(|_, sh| {
                    let left = sh.minion.map_or(18, |m| {
                        if m.mission_done {
                            0
                        } else {
                            (18 - m.mission_progress).max(0)
                        }
                    });
                    vec![18, 10 * sh.g(), left]
                }),
                ..E
            },
        ),
        // Graveyard Skulker (T3 5/5): Activate (0): Destroy another friendly Undead to gain 2 (4) Gold.
        (
            "BG37_870",
            Script {
                activate: Some((
                    0,
                    TargetSpec::FriendlyRaceOther(Races::UNDEAD),
                    |c, me, t| {
                        if t != 0 && c.minion(t).is_some() {
                            c.destroy(t);
                            c.resolve_deaths();
                            c.gain_gold(me.side, 2 * me.g());
                        }
                    },
                )),
                ..E
            },
        ),
        // Ossifier (T4 4/4): Whenever you cast a spell on this, summon 1 (2) 1/1 Skeleton(s). (3 times per turn.)
        (
            "BG37_110",
            Script {
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                on_event: Some(|c, me, e| {
                    if aimed_at_me(c, me, e) {
                        let ok = if let Some(m) = c.minion_mut(me.eid) {
                            if m.counter < 3 {
                                m.counter += 1;
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        if ok {
                            summon_n(c, me, SKELETON, me.g() as usize, false);
                        }
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // Saronite Colossus (T4 4/6): Whenever you would summon an excess minion, give your
        // highest-Health minion +10/+10 (+20/+20).
        (
            "BG37_039",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SummonOverflow { side, .. } if *side == me.side) {
                        let keyed: Vec<(EntityId, i64)> = c.boards[me.side]
                            .iter()
                            .filter(|m| m.alive())
                            .map(|m| (m.eid, m.hp as i64))
                            .collect();
                        if let Some(t) = c.pick_max(keyed) {
                            c.buff(t, 10 * me.g(), 10 * me.g());
                        }
                    }
                }),
                listens: ev::SUMMON_OVERFLOW,
                ..E
            },
        ),
        // Scaretaker (T4 5/4): Activate (1): Cast Unholy Ritual on another Undead (twice).
        (
            "BG37_871",
            Script {
                activate: Some((
                    1,
                    TargetSpec::FriendlyRaceOther(Races::UNDEAD),
                    |c, me, t| {
                        if t != 0 {
                            let rit = cid(UNHOLY_RITUAL);
                            for _ in 0..me.g() {
                                c.you_cast(me.side, rit, 0, t, 0);
                            }
                        }
                    },
                )),
                ..E
            },
        ),
        // Shackled Shade (T5 4/8): Whenever a friendly Deathrattle minion dies, your Undead have
        // +2 (+4) Attack this game (wherever they are).
        (
            "BG37_876",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Died { side, card, .. } = *e
                        && side == me.side
                        && (db().get(card).mech.has(Mech::DEATHRATTLE)
                            || crate::script::script(card).is_some_and(|s| s.deathrattle.is_some()))
                    {
                        c.bump_player_stat(me.side, |st| {
                            st.undead_atk = st.undead_atk.saturating_add(2 * me.g());
                        });
                    }
                }),
                listens: ev::DIED,
                ..E
            },
        ),
        // =====================================================================
        // Aberrations (9)
        // =====================================================================
        // Erupting Eyestalk (T3 1/6): Whenever you summon an Aberration, give this and your Deity
        // +2/+1 (+4/+2).
        (
            "BG37_050",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Summoned { side, eid } = *e
                        && side == me.side
                        && eid != me.eid
                        && c.minion(eid).is_some_and(|m| m.is(Races::ABERRATION))
                    {
                        c.buff(me.eid, 2 * me.g(), me.g());
                        buff_deity(c, me.side, 2 * me.g(), me.g());
                    }
                }),
                listens: ev::SUMMONED,
                ..E
            },
        ),
        // Faceless Necromancer (T3 5/1): Reborn. Activate (0): Discard a card to give your 1 (2)
        // left-most Aberration(s) Reborn until next turn.
        (
            "BG37_512",
            Script {
                activate: Some((0, TargetSpec::Hand, |c, me, t| {
                    if crate::recruit::discard_card(c, me.side, t).is_none() {
                        return;
                    }
                    let abs: Vec<EntityId> = c
                        .friendly_where(me.side, |m| m.is(Races::ABERRATION))
                        .into_iter()
                        .take(me.g() as usize)
                        .collect();
                    for e in abs {
                        c.give_kw_temp(e, Kw::REBORN);
                    }
                })),
                ..E
            },
        ),
        // Sickly Ooze (T3 2/4): Rally: Get 1 (2) Growing Ooze(s).
        (
            "BG37_521",
            Script {
                rally: Some(|c, me, _| give_n(c, me.side, GROWING_OOZE, me.g() as usize)),
                ..E
            },
        ),
        // Underrot Infestor (T4 6/4): Deathrattle: Summon two (four) 1/1 Tentacles. Give them this
        // minion's Attack.
        (
            "BG37_051",
            Script {
                deathrattle: Some(|c, me| {
                    let atk = c
                        .minion(me.eid)
                        .map(|m| m.atk)
                        .or_else(|| c.dead_record(me.side, me.eid).map(|d| d.atk))
                        .unwrap_or(0);
                    let mut pos = me.pos;
                    for _ in 0..(2 * me.g()) {
                        let t = c.new_minion(me.side, cid(TENTACLE));
                        if let Some(tid) = c.summon(me.side, pos, t) {
                            if atk > 0 {
                                c.buff(tid, atk, 0);
                            }
                            pos += 1;
                        }
                    }
                }),
                ..E
            },
        ),
        // Vindictive Preacher (T4 2/7): Avenge (3): Give your Deity +7/+7 (+14/+14).
        (
            "BG37_054",
            Script {
                avenge: Some((3, 3, |c, me| buff_deity(c, me.side, 7 * me.g(), 7 * me.g()))),
                ..E
            },
        ),
        // Ominous Ooze (T5 5/3): Battlecry and Deathrattle: Get 1 (2) Growing Ooze(s).
        (
            "BG37_514",
            Script {
                battlecry: Some(|c, me, _| give_n(c, me.side, GROWING_OOZE, me.g() as usize)),
                deathrattle: Some(|c, me| give_n(c, me.side, GROWING_OOZE, me.g() as usize)),
                ..E
            },
        ),
        // Shambling Shadowfiend (T5 4/8): Activate (0): Discard a card and its neighbors. Gain 1 (2)
        // Gold for each discarded.
        (
            "BG37_052",
            Script {
                activate: Some((0, TargetSpec::Hand, |c, me, t| {
                    let Some(p) = c.owner[me.side] else { return };
                    let Some(idx) = c.g.players[p].hand.iter().position(|h| h.hid == t) else {
                        return;
                    };
                    let mut targets = Vec::with_capacity(3);
                    if idx > 0 {
                        targets.push(c.g.players[p].hand[idx - 1].hid);
                    }
                    targets.push(c.g.players[p].hand[idx].hid);
                    if idx + 1 < c.g.players[p].hand.len() {
                        targets.push(c.g.players[p].hand[idx + 1].hid);
                    }
                    let mut count = 0i32;
                    for hid in targets {
                        if crate::recruit::discard_card(c, me.side, hid).is_some() {
                            count += 1;
                        }
                    }
                    if count > 0 {
                        c.gain_gold(me.side, count * me.g());
                    }
                })),
                ..E
            },
        ),
        // Tainted Tormentor (T5 4/9): Whenever you summon an Aberration, give it +3 (+6) Attack.
        // (Improved by each card you've discarded this game!)
        (
            "BG37_049",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Summoned { side, eid } = *e
                        && side == me.side
                        && eid != me.eid
                        && c.minion(eid).is_some_and(|m| m.is(Races::ABERRATION))
                    {
                        let disc = c.player_ref(me.side).map_or(0, |p| p.stats.cards_discarded);
                        let atk = 3i32.saturating_mul(me.g()).saturating_mul(1 + disc);
                        c.buff(eid, atk, 0);
                    }
                }),
                listens: ev::SUMMONED,
                shown: Some(|c, sh| {
                    let disc = c.player_ref(sh.side).map_or(0, |p| p.stats.cards_discarded);
                    vec![3i32.saturating_mul(sh.g()).saturating_mul(1 + disc)]
                }),
                ..E
            },
        ),
        // Merciless Warden (T6 5/11): Avenge (4): Deal damage equal to this minion's Attack to the
        // highest-Health enemy minion (twice).
        (
            "BG37_510",
            Script {
                avenge: Some((4, 4, |c, me| {
                    let atk = c.minion(me.eid).map_or(0, |m| m.atk);
                    if atk <= 0 {
                        return;
                    }
                    for _ in 0..me.g() {
                        let keyed: Vec<(EntityId, i64)> = c.boards[1 - me.side]
                            .iter()
                            .filter(|m| m.alive())
                            .map(|m| (m.eid, m.hp as i64))
                            .collect();
                        if let Some(t) = c.pick_max(keyed) {
                            c.damage(me.eid, t, atk);
                            c.resolve_deaths();
                        }
                    }
                })),
                ..E
            },
        ),
    ]
}
