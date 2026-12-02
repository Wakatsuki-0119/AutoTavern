//! Patch 37.2 (Season 15: Warped Empire) — Brand-new Major Timewarp cards (44 cards).

use super::*;

const COMMAND_ELEMENTS: &str = "BG37_894";
const GOLDRINN_BLESSING: &str = "BG37_320";
const DRAGONSTORM: &str = "BG37_311";
const SANCTIFY: &str = "BG33_817";
const CORRUPTED_COIN: &str = "BG36_303";
const PLANT: &str = "UNG_999t2t1";

fn buff_all(c: &mut Ctx, side: Side, a: i32, h: i32) {
    for t in c.friendly(side) {
        c.buff(t, a, h);
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        // 01. Timewarped Hardlight (T5 C1 7/7 Mech):
        // Divine Shield. After a friendly Divine Shield prevents damage, gain (twice) that much Attack.
        (
            "BG37_176",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::ShieldPrevented { side, amount, .. } = *e
                        && side == me.side
                        && amount > 0
                    {
                        c.buff(me.eid, amount.saturating_mul(me.g()), 0);
                    }
                }),
                listens: ev::SHIELD_PREVENTED,
                ..E
            },
        ),
        // 02. Timewarped Mecherel (T5 C1 12/5 Mech/Murloc):
        // Divine Shield. After another friendly minion loses Divine Shield, gain Divine Shield.
        (
            "BG37_181",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::ShieldLost { side, eid } = *e
                        && side == me.side
                        && eid != me.eid
                    {
                        c.give_kw(me.eid, Kw::DIVINE_SHIELD);
                    }
                }),
                listens: ev::SHIELD_LOST,
                ..E
            },
        ),
        // 03. Timewarped Thunder Knight (T5 C1 5/5 Elemental):
        // Battlecry and Deathrattle: Get 1 (2) Command the Elements.
        (
            "BG37_Giant_830",
            Script {
                battlecry: Some(|c, me, _| give_n(c, me.side, COMMAND_ELEMENTS, me.g() as usize)),
                deathrattle: Some(|c, me| give_n(c, me.side, COMMAND_ELEMENTS, me.g() as usize)),
                ..E
            },
        ),
        // 04. Timewarped Nether Construct (T5 C2 8/8 Demon/Elemental):
        // Activate (1): Double (Triple) the stats of minions in the Tavern.
        (
            "BG37_Giant_831",
            Script {
                activate: Some((1, TargetSpec::None, |c, me, _| {
                    let targets: Vec<(EntityId, i32, i32)> = c
                        .player_ref(me.side)
                        .map(|p| {
                            p.shop
                                .iter()
                                .filter_map(|s| s.item.as_minion())
                                .map(|m| (m.eid, m.atk, m.max_hp))
                                .collect()
                        })
                        .unwrap_or_default();
                    for (t, a, h) in targets {
                        c.buff(t, a.saturating_mul(me.g()), h.saturating_mul(me.g()));
                    }
                })),
                ..E
            },
        ),
        // 05. Timewarped Slinger (T5 C2 5/5 Murloc):
        // Battlecry: Make another Murloc Golden (two other Murlocs Golden).
        (
            "BG37_Giant_801",
            Script {
                battlecry: Some(|c, me, t| {
                    if t != 0
                        && let Some(m) = c.find_any_mut(t)
                    {
                        make_golden(m);
                    }
                    if me.golden {
                        let cands = c.friendly_where(me.side, |m| {
                            m.eid != me.eid && m.eid != t && m.is(Races::MURLOC) && !m.golden
                        });
                        if let Some(&extra) = c.g.rng.pick(&cands)
                            && let Some(m) = c.minion_mut(extra)
                        {
                            make_golden(m);
                        }
                    }
                }),
                battlecry_target: TargetSpec::AnyRaceOther(Races::MURLOC),
                ..E
            },
        ),
        // 06. Timewarped Flat Tusk (T5 C1 9/6 Quilboar):
        // Whenever you spend 5 Gold, this plays 1 (two) Blood Gem(s) on all your Quilboar. (5 Gold left!)
        (
            "BG37_Giant_810",
            Script {
                on_event: Some(|c, me, e| {
                    gold_counter(c, me, e, 5, |c, me| {
                        for t in c.friendly_where(me.side, |m| m.is(Races::QUILBOAR)) {
                            gems_on(c, me.side, t, me.g());
                        }
                    })
                }),
                listens: ev::GOLD_SPENT,
                shown: Some(|_, sh| vec![5, (5 - sh.counter()).max(0)]),
                ..E
            },
        ),
        // 07. Timewarped Sergeant (T5 C1 8/5 Undead):
        // Deathrattle: Give your other minions +3 (+6) Health.
        // (Improves permanently after this gains Attack! — tracked in `engine::timewarp_stat_watchers`)
        (
            "BG37_Giant_820",
            Script {
                deathrattle: Some(|c, me| {
                    let ctr = c
                        .minion(me.eid)
                        .map(|m| m.counter)
                        .or_else(|| c.dead_record(me.side, me.eid).map(|d| d.counter))
                        .unwrap_or(0);
                    let hp = 3i32.saturating_mul(me.g().saturating_add(ctr));
                    for t in c.friendly_where(me.side, |m| m.eid != me.eid) {
                        c.buff(t, 0, hp);
                    }
                }),
                shown: Some(|_, sh| vec![3i32.saturating_mul(sh.g().saturating_add(sh.counter()))]),
                ..E
            },
        ),
        // 08. Timewarped Wallow (T5 C2 10/10 Neutral):
        // Activate (3): Discover 1 (two) minion(s) of your most common type from Tier 4 or above
        // with Dark Gift(s).
        (
            "BG37_Giant_892",
            Script {
                activate: Some((3, TargetSpec::None, |c, me, _| {
                    let race = c.most_common_race_ex(me.side, true).unwrap_or(Races::NONE);
                    let tier = c.tier(me.side).max(4);
                    let cands = trinkets_p2::pool_where(c, |d| {
                        d.tier >= 4
                            && d.tier <= tier
                            && (race.is_none() || d.races.intersects(race))
                    });
                    for _ in 0..me.g() {
                        trinkets_p2::discover_gifted(c, me.side, me.card, cands.clone(), false);
                    }
                })),
                ..E
            },
        ),
        // 09. Timewarped Tickatus (T5 C1 6/8 Aberration/Demon):
        // Activate (3): Discover 1 (two) Tier 3 Darkmoon Prize(s).
        (
            "BG37_Giant_897",
            Script {
                activate: Some((3, TargetSpec::None, |c, me, _| {
                    for _ in 0..me.g() {
                        darkmoon::discover_prize(c, me.side, me.card, 3);
                    }
                })),
                ..E
            },
        ),
        // 10. Timewarped Fuel (T5 C1 Spell):
        // Discover two Tier 6 minions with Dark Gifts.
        (
            "BG37_Giant_885",
            Script {
                spell: Some(|c, me, _| {
                    let cands = trinkets_p2::pool_where(c, |d| d.tier == 6);
                    for _ in 0..2 {
                        trinkets_p2::discover_gifted(c, me.side, me.card, cands.clone(), false);
                    }
                }),
                ..E
            },
        ),
        // 11. Timewarped Rite of Atrocity (T5 C1 Spell):
        // Choose a minion to get a plain copy of. Then choose a Dark Gift to give it.
        (
            "BG37_Giant_886",
            Script {
                spell: Some(|c, me, t| {
                    let Some(card) = c.find_any(t).map(|m| db().normal_of(m.card)) else {
                        return;
                    };
                    let def = db().get(card);
                    let turn = c.g.turn;
                    let mut gifts: Vec<CardId> = window_gifts(c)
                        .into_iter()
                        .filter(|g| gift_fits(c, me.side, *g, def, def.tier))
                        .collect();
                    c.g.rng.shuffle(&mut gifts);
                    let options: Vec<Item> = gifts
                        .into_iter()
                        .take(3)
                        .map(|g| {
                            let mut m = c.new_minion(me.side, card);
                            m.attached.push(g);
                            gift_init(&mut m, g, turn);
                            Item::Minion(m)
                        })
                        .collect();
                    if options.is_empty() {
                        c.give_card(me.side, card);
                    } else {
                        c.offer_discover(me.side, me.card, options);
                    }
                }),
                spell_target: TargetSpec::FriendlyOrTavern,
                ..E
            },
        ),
        // 12. Timewarped Story (T5 C1 Spell):
        // Give a minion every Bonus Keyword.
        (
            "BG37_Giant_889",
            Script {
                spell: Some(|c, _me, t| {
                    if t == 0 {
                        return;
                    }
                    let mut all = Kw::NONE;
                    for k in BONUS_KWS {
                        all.set(k);
                    }
                    c.give_kw(t, all);
                }),
                spell_target: TargetSpec::FriendlyOrTavern,
                ..E
            },
        ),
        // 13. Timewarped Replicator (T5 C1 12/4 Aberration):
        // Deathrattle: Discard your 2 right-most cards to summon a (Golden) Timewarped Replicator.
        (
            "BG37_515",
            Script {
                deathrattle: Some(|c, me| {
                    let hids: Vec<EntityId> = c
                        .player_ref(me.side)
                        .map(|p| {
                            p.hand
                                .iter()
                                .rev()
                                .filter(|h| crate::recruit::discardable(h))
                                .take(2)
                                .map(|h| h.hid)
                                .collect()
                        })
                        .unwrap_or_default();
                    if hids.len() < 2 {
                        return;
                    }
                    let mut discarded = 0;
                    for hid in hids {
                        if crate::recruit::discard_card(c, me.side, hid).is_some() {
                            discarded += 1;
                        }
                    }
                    if discarded == 2 {
                        summon_n(c, me, "BG37_515", 1, me.golden);
                    }
                }),
                ..E
            },
        ),
        // 14. Timewarped Mirror Mage (T5 C1 9/9 Neutral):
        // Activate (0): Get 1 (2) plain copy(ies) of a random friendly minion (except Timewarped minions).
        (
            "BG37_Giant_826",
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    let cands: Vec<CardId> = c.boards[me.side]
                        .iter()
                        .filter(|m| m.alive() && !db().get(db().normal_of(m.card)).pools.timewarp)
                        .map(|m| db().normal_of(m.card))
                        .collect();
                    if let Some(&card) = c.g.rng.pick(&cands) {
                        for _ in 0..me.g() {
                            c.give_card(me.side, card);
                        }
                    }
                })),
                ..E
            },
        ),
        // 15. Timewarped Nightmare (T5 C2 8/5 Undead):
        // Deathrattle: Give a different friendly Undead "Deathrattle: Summon a (Golden) Timewarped Nightmare."
        (
            "BG37_Giant_822",
            Script {
                deathrattle: Some(|c, me| {
                    let host_card = c
                        .minion(me.eid)
                        .map(|m| m.card)
                        .or_else(|| c.dead_record(me.side, me.eid).map(|d| d.card));
                    let is_self =
                        host_card.is_some_and(|hc| db().normal_of(hc) == cid("BG37_Giant_822"));
                    if is_self {
                        let cands = c.friendly_where(me.side, |m| {
                            m.eid != me.eid && m.is(Races::UNDEAD) && !m.is_card("BG37_Giant_822")
                        });
                        if let Some(&t) = c.g.rng.pick(&cands)
                            && let Some(m) = c.minion_mut(t)
                        {
                            m.gained_dr.push(me.card);
                        }
                    } else {
                        // Running as a gained Deathrattle on another Undead: summon this Nightmare!
                        summon_n(c, me, "BG37_Giant_822", 1, me.golden);
                    }
                }),
                ..E
            },
        ),
        // 16. Timewarped Sabercat (T5 C1 10/6 Beast):
        // Whenever a friendly Deathrattle minion dies, your Tavern spells give an extra +1 (+2) Attack this game.
        (
            "BG37_Giant_823",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Died { side, eid, .. } = *e
                        && side == me.side
                        && c.dead_record(me.side, eid)
                            .is_some_and(|d| d.had_deathrattle)
                    {
                        c.bump_player_stat(me.side, |s| {
                            s.spell_atk = s.spell_atk.saturating_add(me.g());
                        });
                    }
                }),
                listens: ev::DIED,
                ..E
            },
        ),
        // 17. Timewarped Murozond (T5 C3 8/8 Dragon):
        // Activate (0): Discover 1 (two) 2-Cost card(s) from the Major Timewarp.
        (
            "BG37_Giant_893",
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    for _ in 0..me.g() {
                        let cards = timewarp::discover_cards(c, me.side, true, 2, 3, false);
                        let opts: Vec<Item> = cards
                            .into_iter()
                            .map(|x| {
                                if db().get(x).is_minion() {
                                    Item::Minion(c.new_minion(me.side, x))
                                } else {
                                    Item::spell(x)
                                }
                            })
                            .collect();
                        c.offer_discover(me.side, me.card, opts);
                    }
                })),
                ..E
            },
        ),
        // 18. Timewarped Endurer (T5 C2 5/9 Quilboar):
        // After you play a Blood Gem on a minion, give it Resilient until next turn. (3/6 times per turn.)
        (
            "BG37_Giant_811",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::GemPlayed { side, target } = *e
                        && side == me.side
                    {
                        let cap = 3 * me.g();
                        let used = c.minion(me.eid).map_or(cap, |m| m.counter);
                        if used >= cap {
                            return;
                        }
                        if let Some(m) = c.minion_mut(me.eid) {
                            m.counter += 1;
                        }
                        c.give_kw_temp(target, Kw::RESILIENT);
                    }
                }),
                listens: ev::GEM_PLAYED,
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                shown: Some(|_, sh| vec![(3 * sh.g() - sh.counter()).max(0)]),
                ..E
            },
        ),
        // 19. Timewarped Gem Smuggler (T5 C2 6/6 Quilboar):
        // Battlecry and Activate (0): This plays 2 (4) Blood Gems on all your other minions.
        (
            "BG37_Giant_812",
            Script {
                battlecry: Some(|c, me, _| {
                    for t in c.friendly_where(me.side, |m| m.eid != me.eid) {
                        gems_on(c, me.side, t, 2 * me.g());
                    }
                }),
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    for t in c.friendly_where(me.side, |m| m.eid != me.eid) {
                        gems_on(c, me.side, t, 2 * me.g());
                    }
                })),
                ..E
            },
        ),
        // 20. Timewarped Phalanx (T5 C1 5/5 All):
        // Deathrattle: Give a friendly minion of each type +2/+2 (+4/+4) permanently.
        // Improves after you play a minion with no type.
        (
            "BG37_Giant_894",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Played { side, played, .. } = e
                        && *side == me.side
                        && played.source != me.eid
                        && played.races.is_none()
                    {
                        c.counter_perm(me.side, me.eid, 1);
                    }
                }),
                listens: ev::PLAYED,
                deathrattle: Some(|c, me| {
                    let ctr = c
                        .minion(me.eid)
                        .map(|m| m.counter)
                        .or_else(|| c.dead_record(me.side, me.eid).map(|d| d.counter))
                        .unwrap_or(0);
                    let v = 2i32.saturating_mul(me.g()).saturating_mul(1 + ctr);
                    for (t, _) in one_minion_per_type(c, me.side, |m| m.eid != me.eid) {
                        c.buff_perm(me.side, t, v, v);
                    }
                }),
                shown: Some(|_, sh| {
                    let v = 2i32.saturating_mul(sh.g()).saturating_mul(1 + sh.counter());
                    vec![v, v]
                }),
                ..E
            },
        ),
        // 21. Timewarped Amalgadon (T5 C2 8/8 All):
        // Divine Shield, Taunt, Windfury, Venomous. Deathrattle: Summon two (four) 1/1 Plants.
        (
            "BG37_Giant_900",
            Script {
                deathrattle: Some(|c, me| summon_n(c, me, PLANT, (2 * me.g()) as usize, false)),
                ..E
            },
        ),
        // 22. Timewarped Ball of Minions (T5 C2 10/10 All):
        // Activate (3): Give a different friendly minion (double) this minion's stats.
        (
            "BG37_Giant_901",
            Script {
                activate: Some((3, TargetSpec::FriendlyOther, |c, me, t| {
                    if t != 0
                        && let Some((a, h)) = c.minion(me.eid).map(|m| (m.atk, m.max_hp))
                    {
                        c.buff(t, a.saturating_mul(me.g()), h.saturating_mul(me.g()));
                    }
                })),
                ..E
            },
        ),
        // 23. Timewarped Tour Group (T5 C1 6/7 All):
        // Whenever you play a card, give friendly minions of its Tier or higher +2/+2 (+4/+4).
        (
            "BG37_Giant_902",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::CardPlayed { side, card, eid } = *e
                        && side == me.side
                        && eid != me.eid
                    {
                        let tier = db().get(card).tier;
                        for t in c.friendly_where(me.side, |m| db().get(m.card).tier >= tier) {
                            c.buff(t, 2 * me.g(), 2 * me.g());
                        }
                    }
                }),
                listens: ev::CARD_PLAYED,
                ..E
            },
        ),
        // 24. Timewarped Cage Gnawer (T5 C2 4/12 Beast):
        // Whenever another friendly Beast attacks, cast Goldrinn's Blessing (twice).
        (
            "BG37_Giant_303",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Attacks { side, attacker, .. } = *e
                        && side == me.side
                        && attacker != me.eid
                        && c.minion(attacker).is_some_and(|m| m.is(Races::BEAST))
                    {
                        for _ in 0..me.g() {
                            c.cast_spell(me.side, cid(GOLDRINN_BLESSING), 0, 0, 0);
                        }
                    }
                }),
                listens: ev::ATTACKS,
                ..E
            },
        ),
        // 25. Timewarped K'Thir (T5 C2 6/7 Aberration):
        // Activate (0): Discard all cards in your hand. Give your minions +5/+5 (+10/+10) for each discarded.
        (
            "BG37_Giant_526",
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    let hids: Vec<EntityId> = c
                        .player_ref(me.side)
                        .map(|p| {
                            p.hand
                                .iter()
                                .filter(|h| crate::recruit::discardable(h))
                                .map(|h| h.hid)
                                .collect()
                        })
                        .unwrap_or_default();
                    let mut n = 0i32;
                    for hid in hids {
                        if crate::recruit::discard_card(c, me.side, hid).is_some() {
                            n += 1;
                        }
                    }
                    if n > 0 {
                        let v = 5i32.saturating_mul(me.g()).saturating_mul(n);
                        buff_all(c, me.side, v, v);
                    }
                })),
                ..E
            },
        ),
        // 26. Timewarped Converter (T5 C1 7/5 Aberration):
        // Deathrattle: Give your Deity +4/+4 (+8/+8). (Improved by each card you've discarded this game!)
        (
            "BG37_Giant_528",
            Script {
                deathrattle: Some(|c, me| {
                    let n = c.player_ref(me.side).map_or(0, |p| p.stats.cards_discarded);
                    let v = 4i32.saturating_mul(me.g()).saturating_mul(1 + n);
                    buff_deity(c, me.side, v, v);
                }),
                shown: Some(|c, sh| {
                    let n = c.player_ref(sh.side).map_or(0, |p| p.stats.cards_discarded);
                    let v = 4i32.saturating_mul(sh.g()).saturating_mul(1 + n);
                    vec![v, v]
                }),
                ..E
            },
        ),
        // 27. Timewarped Voidpriest (T5 C1 4/8 Aberration):
        // After you discard a card, get a copy of it. (3/6 times per turn.)
        (
            "BG37_Giant_529",
            Script {
                on_event: Some(|c, me, e| {
                    let Event::Discarded { side, card, minion } = *e else {
                        return;
                    };
                    if side != me.side {
                        return;
                    }
                    let cap = 3 * me.g();
                    let used = c.minion(me.eid).map_or(cap, |m| m.counter);
                    if used >= cap {
                        return;
                    }
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter += 1;
                    }
                    if let Some((a, h, kw)) = minion {
                        let mut m = c.new_minion(me.side, card);
                        m.set_stats(a, h);
                        m.give(kw);
                        c.add_to_hand(me.side, Item::Minion(m));
                    } else {
                        c.give_card(me.side, card);
                    }
                }),
                listens: ev::DISCARDED,
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                shown: Some(|_, sh| vec![(3 * sh.g() - sh.counter()).max(0)]),
                ..E
            },
        ),
        // 28. Timewarped Spawn of N'Zoth (T5 C2 7/7 Aberration):
        // Deathrattle: Give (double) this minion's maximum stats to your Deity.
        (
            "BG37_Giant_531",
            Script {
                deathrattle: Some(|c, me| {
                    let (a, h) = c
                        .deathrattle_stats(me.side, me.eid)
                        .unwrap_or_else(|| (db().get(me.card).atk, db().get(me.card).hp));
                    buff_deity(
                        c,
                        me.side,
                        a.saturating_mul(me.g()),
                        h.saturating_mul(me.g()),
                    );
                }),
                ..E
            },
        ),
        // 29. Timewarped Bronze Gatekeeper (T5 C1 1/20 Mech): Magnetic, Resilient.
        ("BG37_Giant_532", E),
        // 30. Timewarped Clunker (T5 C1 6/8 Mech):
        // Activate (2): Discover 3 (6) Magnetic Mechs.
        (
            "BG37_Giant_533",
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    let tier = c.tier(me.side);
                    for _ in 0..(3 * me.g()) {
                        c.discover_minion(me.side, me.card, 3, |d| {
                            d.tier <= tier
                                && d.races.intersects(Races::MECH)
                                && d.kw.has(Kw::MAGNETIC)
                        });
                    }
                })),
                ..E
            },
        ),
        // 31. Timewarped Sanctifier (T5 C2 7/4 Mech):
        // At the end of your turn, cast Sanctify (twice). Repeat for each friendly minion with Divine Shield.
        (
            "BG37_Giant_171",
            Script {
                end_of_turn: Some(|c, me| {
                    let ds = c
                        .friendly_where(me.side, |m| m.has(Kw::DIVINE_SHIELD))
                        .len();
                    for _ in 0..((1 + ds) * me.g() as usize) {
                        c.cast_spell(me.side, cid(SANCTIFY), 0, 0, 0);
                    }
                }),
                ..E
            },
        ),
        // 32. Timewarped Bubblebot (T5 C2 3/8 Mech):
        // Start of Combat: Give adjacent minions Divine Shield. If any already have it, it takes
        // 2 (3) more hits to break.
        (
            "BG37_Giant_172",
            Script {
                start_of_combat: Some(|c, me| {
                    let add: u8 = if me.golden { 3 } else { 2 };
                    for t in c.neighbors(me.eid) {
                        let had = c.minion(t).is_some_and(|m| m.has(Kw::DIVINE_SHIELD));
                        if had {
                            if let Some(m) = c.minion_mut(t) {
                                m.shield_hits = m.shield_hits.saturating_add(add);
                                m.shield_max = m.shield_max.max(m.shield_hits);
                            }
                        } else {
                            c.give_kw(t, Kw::DIVINE_SHIELD);
                        }
                    }
                }),
                ..E
            },
        ),
        // 33. Timewarped Concierge (T5 C1 5/7 Pirate):
        // Tavern spells that give stats cost (1)/(2) less. (Handled in `recruit::spell_price`.)
        ("BG37_Giant_231", E),
        // 34. Timewarped Deliverer (T5 C1 4/9 Pirate):
        // Activate (2): Discover 1 (two) Golden Tier 4 minion(s).
        (
            "BG37_Giant_232",
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    let cands = trinkets_p2::pool_where(c, |d| d.tier == 4);
                    for _ in 0..me.g() {
                        let picks = c.g.rng.sample_indices(cands.len(), 3);
                        let opts: Vec<Item> = picks
                            .into_iter()
                            .map(|i| {
                                let mut m = c.new_minion(me.side, cands[i]);
                                make_golden(&mut m);
                                m.triple_reward = false;
                                Item::Minion(m)
                            })
                            .collect();
                        c.offer_discover(me.side, me.card, opts);
                    }
                })),
                ..E
            },
        ),
        // 35. Timewarped Looter (T5 C2 6/10 Pirate):
        // Whenever the Tavern would offer a minion from Tier 2 (3) or below, it offers a Bounty instead.
        // Handled in `recruit::fill_shop`.
        ("BG37_Giant_233", E),
        // 36. Timewarped Eye of Go'rath (T5 C2 1/1 Aberration):
        // Start of Combat: Gain (double) the stats of your Deity.
        (
            "BG37_Giant_534",
            Script {
                start_of_combat: Some(|c, me| {
                    if let Some((a, h)) = c
                        .player_ref(me.side)
                        .and_then(|p| p.deity.as_ref())
                        .map(|d| (d.atk, d.hp))
                    {
                        c.buff(me.eid, a.saturating_mul(me.g()), h.saturating_mul(me.g()));
                    }
                }),
                ..E
            },
        ),
        // 37. Timewarped Sweet Tooth (T5 C1 8/3 Aberration):
        // Battlecry and Deathrattle: Get 1 (2) Corrupted Coin(s).
        (
            "BG37_Giant_535",
            Script {
                battlecry: Some(|c, me, _| give_n(c, me.side, CORRUPTED_COIN, me.g() as usize)),
                deathrattle: Some(|c, me| give_n(c, me.side, CORRUPTED_COIN, me.g() as usize)),
                ..E
            },
        ),
        // 38. Timewarped Wisdomball (T5 C2 Spell):
        // Your Refreshes this turn will occasionally be helpful. (Handled in `helpful.rs`.)
        (
            "BG37_Giant_887",
            Script {
                spell: Some(|c, me, _| {
                    c.set_turn_data(me.side, cid("BG37_Giant_887"), 1);
                }),
                ..E
            },
        ),
        // 39. Timewarped Mount (T5 C2 5/7 Dragon):
        // Battlecry, Deathrattle, and Rally: Get 1 (2) Dragonstorm(s).
        (
            "BG37_Giant_400",
            Script {
                battlecry: Some(|c, me, _| give_n(c, me.side, DRAGONSTORM, me.g() as usize)),
                deathrattle: Some(|c, me| give_n(c, me.side, DRAGONSTORM, me.g() as usize)),
                rally: Some(|c, me, _| give_n(c, me.side, DRAGONSTORM, me.g() as usize)),
                ..E
            },
        ),
        // 40. Timewarped Engineer (T5 C2 8/10 Dragon):
        // Activate (3): Trigger all friendly end of turn effects (twice).
        (
            "BG37_Giant_401",
            Script {
                activate: Some((3, TargetSpec::None, |c, me, _| {
                    let mult = c.end_of_turn_mult(me.side).saturating_mul(me.g() as u32);
                    c.run_player_hook_times(me.side, |s| s.end_of_turn, mult, "end of turn");
                    c.run_board_hook(me.side, |s| s.end_of_turn, mult, "end of turn");
                })),
                ..E
            },
        ),
        // 41. Timewarped Future Fighter (T5 C2 6/6 Dragon):
        // Battlecry minions in the Tavern cost (1)/(2) less. (Handled in `recruit::slot_price`.)
        ("BG37_Giant_402", E),
        // 42. Timewarped Huhuran (T5 C1 8/9 Beast/Undead):
        // Whenever you play a Deathrattle or Rally minion, trigger its Deathrattles and Rallies (twice).
        (
            "BG37_Giant_500",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Played { side, eid, played } = e
                        && *side == me.side
                        && played.source != me.eid
                    {
                        for _ in 0..me.g() {
                            let has_dr = c.minion(*eid).is_some_and(|m| {
                                crate::script::minion_has(m, crate::script::Hook::Deathrattle)
                                    || !m.gained_dr.is_empty()
                            });
                            if has_dr {
                                c.trigger_deathrattles(me.side, *eid);
                            }
                            let has_rally = c.minion(*eid).is_some_and(|m| {
                                crate::script::minion_has(m, crate::script::Hook::Rally)
                                    && !crate::script::rally_untriggerable(m.card)
                            });
                            if has_rally {
                                c.trigger_rally(me.side, *eid, 0);
                            }
                        }
                    }
                }),
                listens: ev::PLAYED,
                ..E
            },
        ),
        // 43. Timewarped Mosher (T5 C2 10/11 Demon):
        // Resilient. Activate (1): Give another Demon +15 (+30) Health and Resilient.
        (
            "BG37_Giant_502",
            Script {
                activate: Some((1, TargetSpec::AnyRaceOther(Races::DEMON), |c, me, t| {
                    if t != 0 {
                        c.buff(t, 0, 15 * me.g());
                        c.give_kw(t, Kw::RESILIENT);
                    }
                })),
                ..E
            },
        ),
        // 44. Timewarped Terrorguard (T5 C1 7/8 Demon):
        // After you cast a Tavern spell, add 2 (4) Fodders to your next Refresh.
        (
            "BG37_Giant_503",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SpellCast { side, tavern: true, .. } if *side == me.side)
                    {
                        c.add_fodder(me.side, (2 * me.g()) as u8, 1);
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // Returning Major Timewarp Minion — Timewarped Summoner (BG34_Giant_324, T5 6/9):
        // Spellcraft: Choose a minion. Transform all minions in the Tavern into ones of its type, keeping Tiers.
        ("BG34_Giant_324", E),
        (
            "BG34_Giant_324t",
            Script {
                spell: Some(summoning_transform),
                spell_target: TargetSpec::FriendlyOrTavern,
                ..E
            },
        ),
        (
            "BG34_Giant_324_Gt",
            Script {
                spell: Some(summoning_transform),
                spell_target: TargetSpec::FriendlyOrTavern,
                ..E
            },
        ),
    ]
}

fn summoning_transform(c: &mut Ctx, me: Me, t: EntityId) {
    let races = c.find_any(t).map(|m| m.races).unwrap_or(Races::NONE);
    if races.is_none() {
        return;
    }
    let slots: Vec<(EntityId, u8)> = c
        .player_ref(me.side)
        .map(|p| {
            p.shop
                .iter()
                .filter_map(|s| s.item.as_minion())
                .map(|m| (m.eid, db().get(m.card).tier))
                .collect()
        })
        .unwrap_or_default();
    for (eid, tier) in slots {
        if let Some(card) = c.random_minion(|d| d.tier == tier && d.races.intersects(races)) {
            trinkets_p8::transform_any(c, me.side, eid, card);
        }
    }
}
