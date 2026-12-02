//! Patch 37.2 (Season 15: Warped Empire) — Brand-new Minor Timewarp cards (32 cards).

use super::*;
use crate::content::patch_37_2_minions::advance_mission;

const INVOCATIONS: [&str; 4] = [
    "BG37_891", // Invocation of Earth
    "BG37_892", // Invocation of Fire
    "BG37_893", // Invocation of Air
    "BG37_890", // Invocation of Water
];
const GOLDRINN_BLESSING: &str = "BG37_320";
const GROWING_OOZE: &str = "BG36_305";
const ECHOING_ROAR: &str = "BG28_814";
const BANANA: &str = "BG28_897";
const SATELLITE: &str = "BG31_171t";
const APPRENTICE: &str = "BG33_890t";

fn mission_left(sh: &crate::script::Shown, goal: i32) -> i32 {
    let prog = sh.minion.map_or(0, |m| m.mission_progress);
    (goal - prog).max(0)
}

fn discard_random_one(c: &mut Ctx, side: Side) -> bool {
    let Some(p) = c.owner[side] else {
        return false;
    };
    let cands: Vec<EntityId> = c.g.players[p]
        .hand
        .iter()
        .filter(|h| crate::recruit::discardable(h))
        .map(|h| h.hid)
        .collect();
    let Some(&hid) = c.g.rng.pick(&cands) else {
        return false;
    };
    crate::recruit::discard_card(c, side, hid).is_some()
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        // 01. Timewarped Muscle-o-Tron (T3 C1 4/4 Mech):
        // Mission: Magnetize 3 Mechs to this to double (triple) this minion's stats. (3 left!)
        (
            "BG37_170",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Magnetized { side, host, .. } = *e
                        && side == me.side
                        && host == me.eid
                        && advance_mission(c, me.side, me.eid, 1, 3)
                        && let Some((a, h)) = c.minion(me.eid).map(|m| (m.atk, m.max_hp))
                    {
                        c.buff(me.eid, a.saturating_mul(me.g()), h.saturating_mul(me.g()));
                    }
                }),
                listens: ev::MAGNETIZED,
                shown: Some(|_, sh| vec![3, mission_left(sh, 3)]),
                ..E
            },
        ),
        // 02. Timewarped Clan Trainer (T3 C2 4/4 Neutral):
        // Activate (2): Double (Triple) the stats of your two lowest-Attack minions.
        (
            "BG37_Giant_891",
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    let mut list: Vec<(EntityId, i32)> = c.boards[me.side]
                        .iter()
                        .filter(|m| m.alive())
                        .map(|m| (m.eid, m.atk))
                        .collect();
                    c.g.rng.shuffle(&mut list);
                    list.sort_by_key(|x| x.1);
                    for (t, _) in list.into_iter().take(2) {
                        if let Some((a, h)) = c.minion(t).map(|m| (m.atk, m.max_hp)) {
                            c.buff(t, a.saturating_mul(me.g()), h.saturating_mul(me.g()));
                        }
                    }
                })),
                ..E
            },
        ),
        // 03. Timewarped Contortionist (T3 C2 3/5 Murloc):
        // Rally: Your Tavern spells give an extra +1/+1 (+2/+2) this game.
        (
            "BG37_Giant_806",
            Script {
                rally: Some(|c, me, _| {
                    c.bump_player_stat(me.side, |s| {
                        s.spell_atk = s.spell_atk.saturating_add(me.g());
                        s.spell_hp = s.spell_hp.saturating_add(me.g());
                    });
                }),
                ..E
            },
        ),
        // 04. Timewarped Telescope (T3 C2 Spell):
        // Discover a minion of your most common type with a Dark Gift.
        (
            "BG37_Giant_882",
            Script {
                spell: Some(|c, me, _| {
                    let race = c.most_common_race_ex(me.side, true).unwrap_or(Races::NONE);
                    let tier = c.tier(me.side);
                    let cands = trinkets_p2::pool_where(c, |d| {
                        d.tier <= tier && (race.is_none() || d.races.intersects(race))
                    });
                    trinkets_p2::discover_gifted(c, me.side, me.card, cands, false);
                }),
                ..E
            },
        ),
        // 05. Timewarped Outpourer (T3 C2 6/6 Elemental):
        // Whenever you play an Elemental, cast 1 (2) random Elemental Invocation(s) on it.
        (
            "BG37_Giant_835",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Played { side, eid, played } = e
                        && *side == me.side
                        && played.source != me.eid
                        && played.races.intersects(Races::ELEMENTAL)
                    {
                        for _ in 0..me.g() {
                            if let Some(&id) = c.g.rng.pick(&INVOCATIONS)
                                && c.minion(*eid).is_some()
                            {
                                c.cast_spell(me.side, cid(id), 0, *eid, 0);
                            }
                        }
                    }
                }),
                listens: ev::PLAYED,
                ..E
            },
        ),
        // 06. Timewarped Avalanche Caller (T3 C1 4/6 Elemental):
        // Activate (0): Sell a friendly minion to gain its Bonus Keywords and stats (double stats).
        (
            "BG37_Giant_836",
            Script {
                activate: Some((0, TargetSpec::FriendlyOther, |c, me, t| {
                    let Some((idx, a, h, kw)) =
                        c.boards[me.side].iter().position(|m| m.eid == t).map(|i| {
                            let m = &c.boards[me.side][i];
                            (i, m.atk, m.max_hp, m.kw)
                        })
                    else {
                        return;
                    };
                    c.sell_minion(me.side, idx);
                    c.buff(me.eid, a.saturating_mul(me.g()), h.saturating_mul(me.g()));
                    c.give_kw(me.eid, bonus_keywords(kw));
                })),
                ..E
            },
        ),
        // 07. Timewarped Prophet of the Boar (T3 C1 4/8 Quilboar):
        // Taunt. After you play a Quilboar, get 1 (2) Blood Gem(s) and play 1 (2) more on this.
        (
            "BG37_Giant_815",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Played { side, played, .. } = e
                        && *side == me.side
                        && played.source != me.eid
                        && played.races.intersects(Races::QUILBOAR)
                    {
                        give_n(c, me.side, BLOOD_GEM, me.g() as usize);
                        gems_on(c, me.side, me.eid, me.g());
                    }
                }),
                listens: ev::PLAYED,
                ..E
            },
        ),
        // 08. Timewarped Scrapsmith (T3 C1 7/3 Quilboar):
        // Battlecry and Deathrattle: Get 1 (2) Blood Gem(s) that give(s) a Quilboar Taunt,
        // Divine Shield, or Reborn.
        (
            "BG37_Giant_816",
            Script {
                battlecry: Some(|c, me, _| {
                    for _ in 0..me.g() {
                        let data = c.g.rng.pick(&[1, 2, 3]).copied().unwrap_or(1);
                        c.add_to_hand(
                            me.side,
                            Item::Spell {
                                card: cid(BLOOD_GEM),
                                data,
                            },
                        );
                    }
                }),
                deathrattle: Some(|c, me| {
                    for _ in 0..me.g() {
                        let data = c.g.rng.pick(&[1, 2, 3]).copied().unwrap_or(1);
                        c.add_to_hand(
                            me.side,
                            Item::Spell {
                                card: cid(BLOOD_GEM),
                                data,
                            },
                        );
                    }
                }),
                ..E
            },
        ),
        // 09. Timewarped Sr. Scout (T3 C2 7/7 Neutral):
        // When you sell this, Discover 1 (two) Tier 2 minion(s) with Dark Gift(s). (Improves each turn!)
        (
            "BG37_Giant_895",
            Script {
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.find_any_mut(me.eid) {
                        m.counter = (m.counter + 1).min(4);
                    }
                }),
                on_sell: Some(|c, me| {
                    let ctr = c.find_any(me.eid).map_or(0, |m| m.counter);
                    let tier = (2 + ctr).clamp(2, 6) as u8;
                    for _ in 0..me.g() {
                        let cands = trinkets_p2::pool_where(c, |d| d.tier == tier);
                        trinkets_p2::discover_gifted(c, me.side, me.card, cands, false);
                    }
                }),
                shown: Some(|_, sh| vec![(2 + sh.counter()).clamp(2, 6)]),
                flags: flag::TURN_IN_HAND,
                ..E
            },
        ),
        // 10. Timewarped Reflector (T3 C1 7/7 Neutral):
        // After you cast a Tavern spell on a friendly minion, this casts it on the minion to
        // the left of it (twice).
        (
            "BG37_Giant_896",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::SpellCast {
                        side,
                        card,
                        target,
                        tavern: true,
                        data,
                        opt,
                    } = *e
                    else {
                        return;
                    };
                    if side != me.side || target == 0 {
                        return;
                    }
                    // Guard against chaining off our own reflected cast (e.g. if effect_casts_count is on).
                    if c.minion(me.eid).is_some_and(|m| m.counter != 0) {
                        return;
                    }
                    let Some(idx) = c.boards[me.side].iter().position(|m| m.eid == target) else {
                        return;
                    };
                    if idx == 0 {
                        return;
                    }
                    let left = c.boards[me.side][idx - 1].eid;
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 1;
                    }
                    for _ in 0..me.g() {
                        if c.minion(left).is_some() {
                            c.cast_spell(me.side, card, data, left, opt);
                        }
                    }
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // 11. Timewarped Cutlassier (T3 C2 6/5 Pirate):
        // Mission: Add 15 cards to your hand for your Tavern spells to give an extra +5/+5 (+10/+10)
        // this game. (15 left!)
        (
            "BG37_516",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::CardAdded { side, .. } if *side == me.side)
                        && advance_mission(c, me.side, me.eid, 1, 15)
                    {
                        c.bump_player_stat(me.side, |s| {
                            s.spell_atk = s.spell_atk.saturating_add(5 * me.g());
                            s.spell_hp = s.spell_hp.saturating_add(5 * me.g());
                        });
                    }
                }),
                listens: ev::CARD_ADDED,
                shown: Some(|_, sh| vec![15, 5 * sh.g(), 5 * sh.g(), mission_left(sh, 15)]),
                ..E
            },
        ),
        // 12. Timewarped Graverobber (T3 C1 4/6 Neutral):
        // Activate (0): Destroy another friendly minion to gain "Deathrattle: Summon that minion
        // (2 copies of that minion)" until next turn.
        (
            "BG37_Giant_825",
            Script {
                activate: Some((0, TargetSpec::FriendlyOther, |c, me, t| {
                    let Some(card) = c.minion(t).map(|m| m.card) else {
                        return;
                    };
                    c.destroy(t);
                    c.resolve_deaths();
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = card.0 as i32 + 1;
                    }
                })),
                deathrattle: Some(|c, me| {
                    let ctr = c
                        .minion(me.eid)
                        .map(|m| m.counter)
                        .or_else(|| c.dead_record(me.side, me.eid).map(|d| d.counter))
                        .unwrap_or(0);
                    if ctr > 0 {
                        let card = CardId((ctr - 1) as u32);
                        c.summon_card(me.side, me.pos, card, me.g() as usize);
                    }
                }),
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                ..E
            },
        ),
        // 13. Timewarped Piggy Bank (T3 C1 Spell):
        // Gain 2 Gold. (Improves each turn!)
        (
            "BG37_Giant_880",
            Script {
                spell: Some(|c, me, _| c.gain_gold(me.side, 2 + me.data)),
                start_of_turn: Some(|c, me| {
                    if let Some(p) = c.player(me.side)
                        && let Some(h) = p.hand.iter_mut().find(|h| h.hid == me.eid)
                        && let Item::Spell { data, .. } = &mut h.item
                    {
                        *data = data.saturating_add(1);
                    }
                }),
                shown: Some(|_, sh| vec![2 + sh.data]),
                flags: flag::TURN_IN_HAND,
                ..E
            },
        ),
        // 14. Timewarped Morchie (T3 C2 3/6 Neutral):
        // Activate (4): Discover 1 (two) 2-Cost minion(s) from the Minor Timewarp.
        (
            "BG37_Giant_899",
            Script {
                activate: Some((4, TargetSpec::None, |c, me, _| {
                    for _ in 0..me.g() {
                        let cards = timewarp::discover_minions(c, me.side, false, 2, 3);
                        let opts: Vec<Item> = cards
                            .into_iter()
                            .map(|x| Item::Minion(c.new_minion(me.side, x)))
                            .collect();
                        c.offer_discover(me.side, me.card, opts);
                    }
                })),
                ..E
            },
        ),
        // 15. Timewarped Holmes (T3 C1 4/4 Murloc):
        // Activate (0): Guess which minion is in your next opponent's warband to get 1 (2) copy(ies) of it.
        (
            "BG37_Giant_910",
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    let Some(p) = c.owner[me.side] else { return };
                    let o = match c.g.players[p].next_opponent {
                        Some(o) => o,
                        None => match c.g.eliminated.last() {
                            Some(&e) if c.g.players[p].next_is_ghost => e,
                            _ => return,
                        },
                    };
                    let board = c.g.fought_board(o);
                    let theirs: Vec<CardId> = board.iter().map(|m| m.card).collect();
                    let Some(&right) = c.g.rng.pick(&theirs) else {
                        return;
                    };
                    let plain: Vec<CardId> = theirs.iter().map(|x| db().normal_of(*x)).collect();
                    let tier = c.g.players[o].tier;
                    let Some(wrong) = c
                        .random_minion(|d| d.tier <= tier && !plain.contains(&d.cid))
                        .or_else(|| c.random_minion(|d| !plain.contains(&d.cid)))
                    else {
                        return;
                    };
                    c.set_card_data(me.side, db().normal_of(me.card), right.0 as i32 + 1);
                    let mut opts = vec![right, wrong];
                    c.g.rng.shuffle(&mut opts);
                    let items: Vec<Item> = opts
                        .into_iter()
                        .map(|x| Item::Minion(c.new_minion(me.side, x)))
                        .collect();
                    c.offer_discover(me.side, me.card, items);
                })),
                discover_pick: Some(|c, side, source, item| {
                    let normal = db().normal_of(source);
                    let right_raw = c.card_data(side, normal);
                    if right_raw > 0 && item.card() == CardId((right_raw - 1) as u32) {
                        let copies = if db().get(source).normal.is_some() {
                            2
                        } else {
                            1
                        };
                        let plain = db().normal_of(item.card());
                        for _ in 0..copies {
                            c.give_card(side, plain);
                        }
                    }
                    None
                }),
                ..E
            },
        ),
        // 16. Timewarped Amalgam of the Deep (T3 C2 5/6 All):
        // Activate (1): Choose another friendly minion. Discover 1 (2) minion(s) of the same type.
        (
            "BG37_Giant_911",
            Script {
                activate: Some((1, TargetSpec::FriendlyOther, |c, me, t| {
                    let races = c.minion(t).map(|m| m.races).unwrap_or(Races::NONE);
                    if races.is_none() {
                        return;
                    }
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        c.discover_minion(me.side, me.card, 3, |d| {
                            d.tier <= tier && d.races.intersects(races)
                        });
                    }
                })),
                ..E
            },
        ),
        // 17. Timewarped Rylak (T3 C1 6/4 Beast):
        // Taunt. Deathrattle: Trigger the Battlecries of adjacent minions (twice).
        (
            "BG37_Giant_300",
            Script {
                deathrattle: Some(|c, me| {
                    let adj: Vec<EntityId> = if c.on_board(me.eid) {
                        c.neighbors(me.eid)
                    } else {
                        let b = &c.boards[me.side];
                        let mut v = vec![];
                        if me.pos > 0 && me.pos - 1 < b.len() {
                            v.push(b[me.pos - 1].eid);
                        }
                        if me.pos < b.len() {
                            v.push(b[me.pos].eid);
                        }
                        v
                    };
                    for t in adj {
                        if c.minion(t).is_some_and(|m| {
                            crate::script::minion_has(m, crate::script::Hook::Battlecry)
                        }) {
                            for _ in 0..me.g() {
                                c.trigger_battlecry_ext(me.side, t);
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        // 18. Timewarped Fruit Vendor (T3 C1 6/6 Beast):
        // Activate (0): Get 3 (6) Tavern Dish Bananas.
        (
            "BG37_Giant_301",
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    give_n(c, me.side, BANANA, (3 * me.g()) as usize);
                })),
                ..E
            },
        ),
        // 19. Timewarped Cub (T3 C2 8/5 Beast):
        // Deathrattle: Get 1 (2) Goldrinn's Blessing(s).
        (
            "BG37_Giant_302",
            Script {
                deathrattle: Some(|c, me| {
                    give_n(c, me.side, GOLDRINN_BLESSING, me.g() as usize);
                }),
                ..E
            },
        ),
        // 20. Timewarped Necromancer (T3 C1 4/2 Aberration):
        // Reborn. Activate (0): Discard a card to give your (2) left-most Aberration(s) Reborn.
        (
            "BG37_Giant_520",
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    if discard_random_one(c, me.side) {
                        for t in c
                            .friendly_where(me.side, |m| m.is(Races::ABERRATION))
                            .into_iter()
                            .take(me.g() as usize)
                        {
                            c.give_kw(t, Kw::REBORN);
                        }
                    }
                })),
                ..E
            },
        ),
        // 21. Timewarped Soldier (T3 C1 4/6 Aberration):
        // Whenever this gains stats, also give (double) the stats to your Deity.
        // Handled by `engine::Ctx::timewarp_stat_watchers`.
        ("BG37_Giant_521", E),
        // 22. Timewarped Willbreaker (T3 C1 3/5 Aberration):
        // Activate (1): Get 3 (6) random Tavern spells. After you cast one (two), discard the others.
        (
            "BG37_Giant_522",
            Script {
                activate: Some((1, TargetSpec::None, |c, me, _| {
                    let tier = c.tier(me.side);
                    let mut cards = vec![];
                    for _ in 0..(3 * me.g()) {
                        if let Some(s) = c.random_spell(|d| d.tier <= tier) {
                            cards.push(s);
                        }
                    }
                    crate::recruit::give_linked_group(c, me.side, &cards, me.g() as u8);
                })),
                ..E
            },
        ),
        // 23. Timewarped Duke (T3 C1 4/4 Aberration):
        // Has +4/+4 (+8/+8) for each card you've discarded this game (wherever this is).
        // Handled by `engine::bonus_of`.
        ("BG37_Giant_523", E),
        // 24. Timewarped Rot (T3 C2 5/6 Aberration):
        // After you cast a spell on this, get 1 (2) Growing Ooze(s). (2 times per turn.)
        (
            "BG37_Giant_524",
            Script {
                on_event: Some(|c, me, e| {
                    if !aimed_at_me(c, me, e) {
                        return;
                    }
                    let used = c.minion(me.eid).map_or(2, |m| m.counter);
                    if used >= 2 {
                        return;
                    }
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter += 1;
                    }
                    give_n(c, me.side, GROWING_OOZE, me.g() as usize);
                }),
                listens: ev::SPELL_CAST,
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                shown: Some(|_, sh| {
                    let left = (2 - sh.counter()).max(0);
                    if sh.golden { vec![2, left] } else { vec![left] }
                }),
                ..E
            },
        ),
        // 25. Timewarped Tumor (T3 C2 2/8 Aberration):
        // Whenever you discard a minion, gain its Bonus Keywords and stats (double its stats).
        (
            "BG37_Giant_525",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Discarded {
                        side,
                        minion: Some((a, h, kw)),
                        ..
                    } = *e
                        && side == me.side
                    {
                        c.buff(me.eid, a.saturating_mul(me.g()), h.saturating_mul(me.g()));
                        c.give_kw(me.eid, bonus_keywords(kw));
                    }
                }),
                listens: ev::DISCARDED,
                ..E
            },
        ),
        // 26. Timewarped Recyclebot (T3 C2 8/10 Mech):
        // When you sell this, get 1 (2) Magnetic Satellite(s) with this minion's Bonus Keywords and stats.
        (
            "BG37_Giant_170",
            Script {
                on_sell: Some(|c, me| {
                    let Some((a, h, kw)) = c.find_any(me.eid).map(|m| (m.atk, m.max_hp, m.kw))
                    else {
                        return;
                    };
                    let bkw = bonus_keywords(kw);
                    for _ in 0..me.g() {
                        let mut m = c.new_minion(me.side, cid(SATELLITE));
                        m.set_stats(a, h);
                        m.give(bkw);
                        c.add_to_hand(me.side, Item::Minion(m));
                    }
                }),
                ..E
            },
        ),
        // 27. Timewarped Breakout (T3 C1 5/4 Pirate):
        // Battlecry, Deathrattle, and Rally: Get a Lockbox. If you already have one, it opens
        // 1 (2) turn(s) sooner instead.
        (
            "BG37_Giant_230",
            Script {
                battlecry: Some(|c, me, _| lockbox_or_hasten(c, me.side, me.g())),
                deathrattle: Some(|c, me| lockbox_or_hasten(c, me.side, me.g())),
                rally: Some(|c, me, _| lockbox_or_hasten(c, me.side, me.g())),
                ..E
            },
        ),
        // 28. Timewarped Mycologist (T3 C2 5/7 Murloc):
        // Activate (1): Discover a Tavern spell and get a 1/1 Murloc to teach that spell (twice).
        (
            "BG37_Giant_805",
            Script {
                activate: Some((1, TargetSpec::None, |c, me, _| {
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        c.discover_spell(me.side, me.card, 3, |d| d.tier <= tier);
                    }
                })),
                discover_pick: Some(|c, side, _source, item| {
                    let mut a = c.new_minion(side, cid(APPRENTICE));
                    a.counter = item.card().0 as i32 + 1;
                    Some(Item::Minion(a))
                }),
                ..E
            },
        ),
        // 29. Timewarped Assistant (T3 C1 5/6 Demon):
        // Battlecry and Rally: Add 1 (2) Fodder(s) to your next 3 Refreshes.
        (
            "BG37_Giant_304",
            Script {
                battlecry: Some(|c, me, _| c.add_fodder(me.side, me.g() as u8, 3)),
                rally: Some(|c, me, _| c.add_fodder(me.side, me.g() as u8, 3)),
                ..E
            },
        ),
        // 30. Timewarped Picky Eater (T3 C2 3/3 Demon):
        // Activate (0): Choose a minion in the Tavern. Consume it to gain its Bonus Keywords
        // and stats (double its stats).
        (
            "BG37_Giant_305",
            Script {
                activate: Some((0, TargetSpec::Tavern, |c, me, t| {
                    if let Some(kw) = c.consume(me.side, me.eid, t, me.g()) {
                        c.give_kw(me.eid, bonus_keywords(kw));
                    }
                })),
                ..E
            },
        ),
        // 31. Timewarped Reverber Drake (T3 C2 4/4 Dragon):
        // Activate (0): Cast Echoing Roar on this and another friendly minion (twice).
        (
            "BG37_Giant_306",
            Script {
                activate: Some((0, TargetSpec::FriendlyOther, |c, me, t| {
                    for _ in 0..me.g() {
                        c.cast_spell(me.side, cid(ECHOING_ROAR), 0, me.eid, 0);
                        if t != 0 && c.minion(t).is_some() {
                            c.cast_spell(me.side, cid(ECHOING_ROAR), 0, t, 0);
                        }
                    }
                })),
                ..E
            },
        ),
        // 32. Timewarped Traverser (T3 C1 6/8 Dragon):
        // At the end of your turn, get 1 (2) random Chromadrake(s) and trigger its (their) Battlecry(ies).
        (
            "BG37_Giant_307",
            Script {
                end_of_turn: Some(|c, me| {
                    for _ in 0..me.g() {
                        if let Some(&id) = c.g.rng.pick(&CHROMADRAKES) {
                            let card = cid(id);
                            c.give_card(me.side, card);
                            c.trigger_battlecry_part(me.side, me.eid, card, 0, 0, 1);
                        }
                    }
                }),
                ..E
            },
        ),
        // Returning Minor Timewarp Spell — Timewarped Scroll (BG34_Treasure_610, T3 C1):
        // Each turn this is in your hand, transform into a random 2-Cost card from the Minor Timewarp.
        (
            "BG34_Treasure_610",
            Script {
                spell: Some(|_, _, _| {}),
                start_of_turn: Some(|c, me| {
                    let cards = timewarp::discover_cards(c, me.side, false, 2, 1, false);
                    let Some(&picked) = cards.first() else {
                        return;
                    };
                    let new_item = if db().get(picked).is_minion() {
                        Item::Minion(c.new_minion(me.side, picked))
                    } else {
                        Item::spell(picked)
                    };
                    if let Some(p) = c.player(me.side)
                        && let Some(h) = p.hand.iter_mut().find(|h| h.hid == me.eid)
                    {
                        h.item = new_item;
                    }
                }),
                flags: flag::TURN_IN_HAND,
                ..E
            },
        ),
    ]
}
