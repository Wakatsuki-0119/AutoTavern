//! Patch 37.2 returning minions (21 non-vanilla returning minions), returning spell
//! (`Deepwater Clan`), and returning Minor Timewarp minion (`Timewarped Vaelastrasz`).

use super::*;

const AUTOMATON: &str = "BG_TTN_401";
const TABBYCAT: &str = "BG_CFM_315t";
const TOMB_TURNING: &str = "BG34_888";
const DEEPWATER_CLAN: &str = "BG35_149";
const ECHOING_ROAR: &str = "BG28_814";

fn give_random_bonus_kw(c: &mut Ctx, eid: EntityId) {
    let Some(has) = c.find_any(eid).map(|m| m.kw) else {
        return;
    };
    let missing: Vec<Kw> = Kw::BONUS.into_iter().filter(|k| !has.has(*k)).collect();
    if let Some(&k) = c.g.rng.pick(&missing) {
        c.give_kw(eid, k);
    }
}

fn give_kw_gem(c: &mut Ctx, side: Side, data: i32, count: usize) {
    for _ in 0..count {
        c.add_to_hand(
            side,
            Item::Spell {
                card: cid(BLOOD_GEM),
                data,
            },
        );
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        // Alleycat (T1 Beast): Battlecry: Summon a 1/1 (2/2) Tabbycat.
        (
            "BG_CFM_315",
            Script {
                battlecry: Some(|c, me, _| summon_n(c, me, TABBYCAT, 1, me.golden)),
                ..E
            },
        ),
        // Ancestral Automaton (T2 Mech): Has +3/+2 (+6/+4) for each OTHER Ancestral Automaton
        // you've summoned this game (wherever this is). Bonus applied in `engine::bonus_of`.
        (
            "BG_TTN_401",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Summoned { side, eid } = *e
                        && side == me.side
                        && eid == me.eid
                    {
                        if let Some(m) = c.minion_mut(me.eid) {
                            m.counter = 1;
                        }
                        c.bump_player_stat(me.side, |st| {
                            st.automatons_summoned = st.automatons_summoned.saturating_add(1);
                        });
                    }
                }),
                listens: ev::SUMMONED,
                ..E
            },
        ),
        // Auto Assembler (T4 Mech): Magnetic. Deathrattle: Summon 1 (2) Ancestral Automaton(s).
        (
            "BG32_172",
            Script {
                deathrattle: Some(|c, me| summon_n(c, me, AUTOMATON, me.g() as usize, false)),
                ..E
            },
        ),
        // Deflect-o-Bot (T3 Mech): Divine Shield. Whenever you summon a Mech during combat,
        // gain +2 (+4) Attack and Divine Shield.
        (
            "BGS_071",
            Script {
                on_event: Some(|c, me, e| {
                    if c.combat
                        && let Event::Summoned { side, eid } = *e
                        && side == me.side
                        && eid != me.eid
                        && c.minion(eid).is_some_and(|m| m.is(Races::MECH))
                    {
                        c.buff(me.eid, 2 * me.g(), 0);
                        c.give_kw(me.eid, Kw::DIVINE_SHIELD);
                    }
                }),
                listens: ev::SUMMONED,
                ..E
            },
        ),
        // Kangor's Apprentice (T5 Neutral): Deathrattle: Summon plain copies of your first 2 (4)
        // Mechs that died this combat.
        (
            "BGS_012",
            Script {
                deathrattle: Some(|c, me| {
                    let cards: Vec<CardId> = c.cs[me.side]
                        .dead
                        .iter()
                        .filter(|d| d.races.intersects(Races::MECH))
                        .take((2 * me.g()) as usize)
                        .map(|d| db().normal_of(d.card))
                        .collect();
                    let mut pos = me.pos;
                    for card in cards {
                        let m = c.new_minion(me.side, card);
                        if c.summon(me.side, pos, m).is_some() {
                            pos += 1;
                        }
                    }
                }),
                ..E
            },
        ),
        // Scrap Scraper (T5 Mech): Deathrattle: Get 1 (2) random Magnetic Mech(s).
        (
            "BG26_148",
            Script {
                deathrattle: Some(|c, me| {
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        if let Some(m) = c.random_minion(|d| {
                            d.races.intersects(Races::MECH)
                                && d.kw.has(Kw::MAGNETIC)
                                && d.tier <= tier
                        }) {
                            c.give_card(me.side, m);
                        }
                    }
                }),
                ..E
            },
        ),
        // Clunker Junker (T4 Mech): Battlecry: Choose a friendly Mech. Discover 1 (2) Mech(s) to
        // Magnetize to it.
        (
            "BG29_503",
            Script {
                battlecry_target: TargetSpec::FriendlyRace(Races::MECH),
                battlecry: Some(|c, me, t| {
                    let host = if t != 0 {
                        t
                    } else {
                        let mechs = c.friendly_where(me.side, |m| m.is(Races::MECH));
                        match c.g.rng.pick(&mechs) {
                            Some(&e) => e,
                            None => return,
                        }
                    };
                    c.set_card_data(me.side, db().normal_of(me.card), host as i32);
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        c.discover_minion(me.side, me.card, 3, |d| {
                            d.races.intersects(Races::MECH)
                                && d.kw.has(Kw::MAGNETIC)
                                && d.tier <= tier
                        });
                    }
                }),
                discover_pick: Some(|c, side, source, item| {
                    let host = c.card_data(side, db().normal_of(source)) as EntityId;
                    if host != 0
                        && c.minion(host).is_some()
                        && let Item::Minion(mag) = item
                    {
                        crate::recruit::magnetize_onto(c, side, host, mag);
                        return None;
                    }
                    Some(item)
                }),
                ..E
            },
        ),
        // Reef Explorer (T4 Neutral): Battlecry: Discover 1 (2) minion(s) of a type you don't control.
        (
            "BG23_016",
            Script {
                battlecry: Some(|c, me, _| {
                    let controlled = c.boards[me.side]
                        .iter()
                        .filter(|m| m.alive() && m.races != Races::ALL)
                        .fold(Races::NONE, |a, m| a.union(m.races));
                    let tier = c.tier(me.side);
                    let missing = c.g.lobby_races.0 & !controlled.0;
                    for _ in 0..me.g() {
                        if missing != 0 {
                            let mask = Races(missing);
                            c.discover_minion(me.side, me.card, 3, |d| {
                                d.tier <= tier && d.races != Races::ALL && d.races.intersects(mask)
                            });
                        } else {
                            c.discover_minion(me.side, me.card, 3, |d| d.tier <= tier);
                        }
                    }
                }),
                ..E
            },
        ),
        // Apprentice of Sefin (T4 Murloc): At the end of your turn, gain +2/+2 (+4/+4) and 1 (2)
        // random Bonus Keyword(s).
        (
            "BG32_332",
            Script {
                end_of_turn: Some(|c, me| {
                    c.buff(me.eid, 2 * me.g(), 2 * me.g());
                    for _ in 0..me.g() {
                        give_random_bonus_kw(c, me.eid);
                    }
                }),
                ..E
            },
        ),
        // Deepwater Chieftain (T4 Murloc): Battlecry and Deathrattle: Get 1 (2) Deepwater Clan(s).
        (
            "BG35_143",
            Script {
                battlecry: Some(|c, me, _| give_n(c, me.side, DEEPWATER_CLAN, me.g() as usize)),
                deathrattle: Some(|c, me| give_n(c, me.side, DEEPWATER_CLAN, me.g() as usize)),
                ..E
            },
        ),
        // Deepwater Clan (T4 2-Cost Tavern Spell): Give a minion +2/+2. Give your Murlocs +2/+2.
        (
            "BG35_149",
            Script {
                spell_target: TargetSpec::FriendlyOrTavern,
                spell: Some(|c, me, t| {
                    spell_buff(c, me, t, 2, 2);
                    let (ea, eh) = c.spell_extra(me.side);
                    let (a, h) = (2i32.saturating_add(ea), 2i32.saturating_add(eh));
                    for m in c.friendly_where(me.side, |m| m.is(Races::MURLOC)) {
                        c.buff(m, a, h);
                    }
                }),
                shown: Some(|c, sh| {
                    let (ea, eh) = c.spell_extra(sh.side);
                    let (a, h) = (2i32.saturating_add(ea), 2i32.saturating_add(eh));
                    vec![a, h, a, h]
                }),
                ..E
            },
        ),
        // Reverber Drake (T3 Dragon): Battlecry: Cast Echoing Roar on a friendly Dragon (twice).
        (
            "BG31_300",
            Script {
                battlecry_target: TargetSpec::FriendlyRace(Races::DRAGON),
                battlecry: Some(|c, me, t| {
                    let target = if t != 0 {
                        t
                    } else {
                        let cands = c.friendly_where(me.side, |m| m.is(Races::DRAGON));
                        match c.g.rng.pick(&cands) {
                            Some(&e) => e,
                            None => return,
                        }
                    };
                    let roar = cid(ECHOING_ROAR);
                    for _ in 0..me.g() {
                        c.you_cast(me.side, roar, 0, target, 0);
                    }
                }),
                ..E
            },
        ),
        // Fire-forged Evoker (T6 Dragon): Start of Combat: Give your Dragons +2/+2 (+4/+4).
        // Improves permanently after you cast a Tavern spell.
        (
            "BG32_822",
            Script {
                start_of_combat: Some(|c, me| {
                    let k = 2i32.saturating_mul(
                        me.g()
                            .saturating_add(c.minion(me.eid).map_or(0, |m| m.counter)),
                    );
                    for t in c.friendly_where(me.side, |m| m.is(Races::DRAGON)) {
                        c.buff(t, k, k);
                    }
                }),
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SpellCast { side, tavern: true, .. } if *side == me.side)
                    {
                        c.counter_perm(me.side, me.eid, me.g());
                    }
                }),
                listens: ev::SPELL_CAST,
                shown: Some(|_, sh| {
                    let k = 2i32.saturating_mul(sh.g().saturating_add(sh.counter()));
                    vec![k, k]
                }),
                flags: flag::IMPROVES,
                ..E
            },
        ),
        // Moon-Bacon Jazzer (T2 Quilboar): Battlecry: Your Blood Gems give an extra +1 (+2) Health this game.
        (
            "BG26_159",
            Script {
                battlecry: Some(|c, me, _| gem_bonus(c, me.side, 0, me.g())),
                ..E
            },
        ),
        // Prickly Piper (T3 Quilboar): Deathrattle: Your Blood Gems give an extra +1 (+2) Attack this game.
        (
            "BG26_160",
            Script {
                deathrattle: Some(|c, me| gem_bonus(c, me.side, me.g(), 0)),
                ..E
            },
        ),
        // Three Lil' Quilboar (T5 Quilboar): Deathrattle: This plays 3 (6) Blood Gems on all your Quilboar.
        (
            "BG26_867",
            Script {
                deathrattle: Some(|c, me| {
                    for t in c.friendly_where(me.side, |m| m.is(Races::QUILBOAR)) {
                        gems_on(c, me.side, t, 3 * me.g());
                    }
                }),
                ..E
            },
        ),
        // Hog Watcher (T5 Neutral): Battlecry: Get 1 (2) Blood Gem(s) that also give a Quilboar Divine Shield.
        (
            "BG33_888",
            Script {
                battlecry: Some(|c, me, _| give_kw_gem(c, me.side, 2, me.g() as usize)),
                ..E
            },
        ),
        // Bristleback Bully (T2 Quilboar): Taunt. Deathrattle: Get 1 (2) Blood Gem(s) that also give a Quilboar Taunt.
        (
            "BG35_432",
            Script {
                deathrattle: Some(|c, me| give_kw_gem(c, me.side, 1, me.g() as usize)),
                ..E
            },
        ),
        // Redtusk Thornraiser (T4 Quilboar): At the end of your turn, get 1 (2) Blood Gem(s) that also give a Quilboar Reborn.
        (
            "BG35_433",
            Script {
                end_of_turn: Some(|c, me| give_kw_gem(c, me.side, 3, me.g() as usize)),
                ..E
            },
        ),
        // Earthsong Shaman (T6 Quilboar): Windfury. At the end of your turn, this plays a (2) Blood
        // Gem(s) on your minions. Repeat for each Bonus Keyword this has.
        (
            "BG35_431",
            Script {
                end_of_turn: Some(|c, me| {
                    let kw = c.minion(me.eid).map_or(Kw::NONE, |m| m.kw);
                    let bonus_count = Kw::BONUS.into_iter().filter(|k| kw.has(*k)).count() as i32;
                    let reps = (1 + bonus_count).saturating_mul(me.g());
                    for t in c.friendly(me.side) {
                        gems_on(c, me.side, t, reps);
                    }
                }),
                ..E
            },
        ),
        // Wintergrasp Ghoul (T5 Undead): Deathrattle: Get 1 (2) Tomb Turning(s).
        (
            "BG34_694",
            Script {
                deathrattle: Some(|c, me| give_n(c, me.side, TOMB_TURNING, me.g() as usize)),
                ..E
            },
        ),
        // Void Pup Trainer (T5 Demon): Battlecry: Give minions in the Tavern from Tier 3 and below
        // +3/+3 (+6/+6) this game.
        (
            "BG35_152",
            Script {
                battlecry: Some(|c, me, _| {
                    let v = 3 * me.g();
                    if let Some(p) = c.player(me.side) {
                        p.stats.tavern_t3_atk = p.stats.tavern_t3_atk.saturating_add(v);
                        p.stats.tavern_t3_hp = p.stats.tavern_t3_hp.saturating_add(v);
                    }
                    if let Some(p) = c.owner[me.side] {
                        let sids: Vec<EntityId> = c.g.players[p]
                            .shop
                            .iter()
                            .filter(|s| s.item.as_minion().is_some_and(|m| m.tier <= 3))
                            .map(|s| s.sid)
                            .collect();
                        for sid in sids {
                            c.buff(sid, v, v);
                        }
                    }
                }),
                ..E
            },
        ),
        // Timewarped Vaelastrasz (Minor Timewarp, returned in 37.2): Rally: Get 1 (2) random Dragon(s).
        (
            "BG34_Giant_585",
            Script {
                rally: Some(|c, me, _| {
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        if let Some(d) =
                            c.random_minion(|d| d.races.intersects(Races::DRAGON) && d.tier <= tier)
                        {
                            c.give_card(me.side, d);
                        }
                    }
                }),
                ..E
            },
        ),
    ]
}
