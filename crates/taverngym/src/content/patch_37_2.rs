//! Patch 37.2 (Battlegrounds Season 15: Warped Empire) — Phase 1 scripts:
//! - 2 new heroes: Eternus (Dawn of the Infinite), Vanessa the Ringleader (Strategic Edge)
//! - 1 new Deity: N'Zoth (BGFYM_009, awakens after 3 Aberrations die, returns to sleep on death)
//! - Growing Ooze (BG36_305; discard scaling runs in `content::on_discard`)
//! - 9 new Tavern spells (4 Elemental Invocations, Command the Elements, Dragonstorm,
//!   Goldrinn's Blessing, Tumultuous Growth, Unholy Ritual) + 2 changed returning spells
//!   (Echoing Roar, Sanctify)
//! - 19 changed returning minions + Timewarped Goldrinn

use super::*;

const ANY: TargetSpec = TargetSpec::FriendlyOrTavern;

fn sp(f: crate::script::FxT) -> Script {
    Script {
        spell: Some(f),
        ..E
    }
}

fn tsp(spec: TargetSpec, f: crate::script::FxT) -> Script {
    Script {
        spell_target: spec,
        spell: Some(f),
        ..E
    }
}

fn buff_all(c: &mut Ctx, side: Side, a: i32, h: i32) {
    for t in c.friendly(side) {
        c.buff(t, a, h);
    }
}

fn buff_race(c: &mut Ctx, side: Side, race: Races, a: i32, h: i32) {
    for t in c.friendly_where(side, |m| m.races.intersects(race)) {
        c.buff(t, a, h);
    }
}
const INVOCATIONS: [&str; 4] = [
    "BG37_891", // Invocation of Earth (+3/+3, Taunt)
    "BG37_892", // Invocation of Fire (+4/+4, Reborn)
    "BG37_893", // Invocation of Air (+5/+5, Windfury)
    "BG37_890", // Invocation of Water (+6/+6, Divine Shield)
];

fn elemental_invocation(a: i32, h: i32, kw: Kw) -> Script {
    Script {
        spell_target: ANY,
        spell: Some(match kw {
            Kw::TAUNT => |c, me, t| {
                spell_buff(c, me, t, 3, 3);
                if c.find_any(t)
                    .is_some_and(|m| m.races.intersects(Races::ELEMENTAL))
                {
                    c.give_kw_temp(t, Kw::TAUNT);
                }
            },
            Kw::REBORN => |c, me, t| {
                spell_buff(c, me, t, 4, 4);
                if c.find_any(t)
                    .is_some_and(|m| m.races.intersects(Races::ELEMENTAL))
                {
                    c.give_kw_temp(t, Kw::REBORN);
                }
            },
            Kw::WINDFURY => |c, me, t| {
                spell_buff(c, me, t, 5, 5);
                if c.find_any(t)
                    .is_some_and(|m| m.races.intersects(Races::ELEMENTAL))
                {
                    c.give_kw_temp(t, Kw::WINDFURY);
                }
            },
            _ => |c, me, t| {
                spell_buff(c, me, t, 6, 6);
                if c.find_any(t)
                    .is_some_and(|m| m.races.intersects(Races::ELEMENTAL))
                {
                    c.give_kw_temp(t, Kw::DIVINE_SHIELD);
                }
            },
        }),
        shown: Some(match (a, h) {
            (3, 3) => |c, sh| shown_spell_stats(c, sh, 3, 3),
            (4, 4) => |c, sh| shown_spell_stats(c, sh, 4, 4),
            (5, 5) => |c, sh| shown_spell_stats(c, sh, 5, 5),
            _ => |c, sh| shown_spell_stats(c, sh, 6, 6),
        }),
        ..E
    }
}

fn give_random_bonus(c: &mut Ctx, eid: EntityId) {
    let Some(has) = c.find_any(eid).map(|m| m.kw) else {
        return;
    };
    let missing: Vec<Kw> = Kw::BONUS.into_iter().filter(|k| !has.has(*k)).collect();
    if let Some(&k) = c.g.rng.pick(&missing) {
        c.give_kw(eid, k);
    }
}

fn goldrinn_blessing_cast(c: &mut Ctx, side: Side) {
    let (ea, eh) = c.spell_extra(side);
    let a = 1i32.saturating_add(ea);
    let h = 1i32.saturating_add(eh);
    c.bump_player_stat(side, |st| {
        st.beast_atk = st.beast_atk.saturating_add(a);
        st.beast_hp = st.beast_hp.saturating_add(h);
    });
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        // =====================================================================
        // New Heroes (2)
        // =====================================================================
        // Eternus — Dawn of the Infinite:
        // "Skip your first turn to visit the Major Timewarp instead. Lock cards you buy until
        // you spend 45 Gold. (45 left!)"
        (
            "BG37_HERO_301p",
            Script {
                start_of_turn: Some(|c, me| {
                    if c.g.turn == 1 {
                        if let Some(p) = c.player(me.side) {
                            p.gold = 0;
                            p.skipping = true;
                        }
                        timewarp::open(c, me.side, true);
                    }
                }),
                flags: flag::PASSIVE,
                hero_power_uses: 0,
                ..E
            },
        ),
        // Vanessa the Ringleader — Strategic Edge (2 Gold):
        // "Discover a Tier 1 minion. (Improved by each minion you've bought this turn!)"
        (
            "BG37_HERO_300p",
            Script {
                hero_power: Some(|c, me, _| {
                    let bought = c
                        .player_ref(me.side)
                        .map_or(0, |p| p.stats.minions_bought_turn);
                    let tier = (1 + bought).clamp(1, 6) as u8;
                    c.discover_minion(me.side, me.card, 3, |d| d.tier == tier);
                }),
                shown: Some(|c, sh| {
                    let bought = c
                        .player_ref(sh.side)
                        .map_or(0, |p| p.stats.minions_bought_turn);
                    vec![(1 + bought).clamp(1, 6)]
                }),
                ..E
            },
        ),
        // =====================================================================
        // New Deity & Token (2)
        // =====================================================================
        // N'Zoth (Deity): Tier 1 Aberration 1/1, Deity (3), Taunt.
        // "Deathrattle: Return to sleep. Reawakens after 3 friendly Aberrations die (except Deities)."
        (
            "BGFYM_009",
            Script {
                innate: Kw::TAUNT,
                deathrattle: Some(|c, me| {
                    if c.combat {
                        c.cs[me.side].deity_awakened = false;
                        c.cs[me.side].aberration_deaths = 0;
                        c.cs[me.side].deity_eid = 0;
                    }
                }),
                ..E
            },
        ),
        // Growing Ooze: Tier 1 Aberration 2/1. Discard logic runs in `content::on_discard`.
        ("BG36_305", Script { ..E }),
        // =====================================================================
        // New Tavern Spells (9) + Returning Changed Tavern Spells (2)
        // =====================================================================
        // Elemental Invocations (4)
        ("BG37_891", elemental_invocation(3, 3, Kw::TAUNT)),
        ("BG37_892", elemental_invocation(4, 4, Kw::REBORN)),
        ("BG37_893", elemental_invocation(5, 5, Kw::WINDFURY)),
        ("BG37_890", elemental_invocation(6, 6, Kw::DIVINE_SHIELD)),
        // Command the Elements [3 Cost, T5]: Get all 4 Elemental Invocations.
        (
            "BG37_894",
            sp(|c, me, _| {
                for id in INVOCATIONS {
                    c.give_card(me.side, cid(id));
                }
            }),
        ),
        // Dragonstorm [3 Cost, T6]: Give your Dragons "At the end of your turn, gain +2/+2."
        (
            "BG37_311",
            Script {
                spell: Some(|c, me, _| {
                    let (ea, eh) = c.spell_extra(me.side);
                    let a = 2i32.saturating_add(ea);
                    let h = 2i32.saturating_add(eh);
                    let dragons = c.friendly_where(me.side, |m| m.races.intersects(Races::DRAGON));
                    for eid in dragons {
                        // Store (a, h) packed or use base attachment + counter via attachment_data
                        if let Some(m) = c.find_any_mut(eid) {
                            m.attach(me.card, a.clamp(0, 0x7fff) | (h.clamp(0, 0x7fff) << 16));
                        }
                    }
                }),
                end_of_turn: Some(|c, me| {
                    let a = (me.data & 0xffff).max(2);
                    let h = ((me.data >> 16) & 0xffff).max(2);
                    c.buff(me.eid, a, h);
                }),
                shown: Some(|c, sh| shown_spell_stats(c, sh, 2, 2)),
                ..E
            },
        ),
        // Goldrinn's Blessing [1 Cost, T4]: Your Beasts have +1/+1 this game (wherever they are).
        (
            "BG37_320",
            Script {
                spell: Some(|c, me, _| goldrinn_blessing_cast(c, me.side)),
                shown: Some(|c, sh| shown_spell_stats(c, sh, 1, 1)),
                ..E
            },
        ),
        // Tumultuous Growth [2 Cost, T4]: Choose a minion. Cast 2 random Tavern spells (targeting it if possible).
        (
            "BG37_901",
            tsp(ANY, |c, me, t| {
                let tier = c.tier(me.side);
                for _ in 0..2 {
                    if let Some(s) = c.random_spell(|d| d.tier <= tier && d.cid != me.card) {
                        let target = if c.find_any(t).is_some() { t } else { 0 };
                        c.you_cast(me.side, s, 0, target, 0);
                    }
                }
            }),
        ),
        // Unholy Ritual [1 Cost, T3]: Give an Undead "Deathrattle: Summon two 1/1 Skeletons."
        (
            "BG37_900",
            Script {
                spell_target: TargetSpec::FriendlyRace(Races::UNDEAD),
                spell: Some(|c, me, t| {
                    if let Some(m) = c.find_any_mut(t) {
                        m.attach(me.card, 0);
                    }
                }),
                deathrattle: Some(|c, me| {
                    for _ in 0..2 {
                        let sk = c.new_minion(me.side, cid(SKELETON));
                        c.summon(me.side, me.pos, sk);
                    }
                }),
                ..E
            },
        ),
        // Echoing Roar (Returning w/ Changes, 37.2): [2 Cost] Give a friendly minion "At the end of your turn, gain +3/+3."
        (
            "BG28_814",
            Script {
                spell_target: TargetSpec::Friendly,
                spell: Some(|c, me, t| {
                    let (ea, eh) = c.spell_extra(me.side);
                    let a = 3i32.saturating_add(ea);
                    let h = 3i32.saturating_add(eh);
                    if let Some(m) = c.find_any_mut(t) {
                        m.attach(me.card, a.clamp(0, 0x7fff) | (h.clamp(0, 0x7fff) << 16));
                    }
                }),
                end_of_turn: Some(|c, me| {
                    let a = (me.data & 0xffff).max(3);
                    let h = ((me.data >> 16) & 0xffff).max(3);
                    c.buff(me.eid, a, h);
                }),
                shown: Some(|c, sh| shown_spell_stats(c, sh, 3, 3)),
                ..E
            },
        ),
        // Sanctify (Returning w/ Changes, 37.2): [Tier 4] Give your minions with Divine Shield +4 Attack.
        (
            "BG33_817",
            Script {
                spell: Some(|c, me, _| {
                    let (ea, eh) = c.spell_extra(me.side);
                    let a = 4i32.saturating_add(ea);
                    let shielded = c.friendly_where(me.side, |m| m.has(Kw::DIVINE_SHIELD));
                    for eid in shielded {
                        c.buff(eid, a, eh);
                    }
                }),
                shown: Some(|c, sh| {
                    let (ea, _) = c.spell_extra(sh.side);
                    vec![4i32.saturating_add(ea)]
                }),
                ..E
            },
        ),
        // =====================================================================
        // Returning Minions with Changes (19) + Timewarped Goldrinn
        // =====================================================================
        // Free Travel Winner (37.2): Mission: Once this minion survives combat, get a Triple Reward (2).
        // Uses `m.counter == 1` on the persistent board copy (set by a persistent DIED watcher
        // during combat, same pattern as Timewarped Winner) to track whether it died last combat.
        (
            "BG30_103",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Played { eid, .. } | Event::Summoned { eid, .. } if *eid == me.eid)
                    {
                        let card = db().normal_of(me.card);
                        if let Some(p) = c.player(me.side)
                            && !p.effects.iter().any(|x| x.card == card)
                        {
                            p.effects
                                .push(crate::state::PlayerEffect { card, stacks: 1 });
                        }
                    }
                }),
                listens: ev::PLAYED | ev::SUMMONED,
                persistent_event: Some(|c, me, e| {
                    if let Event::Died {
                        side, eid, card, ..
                    } = e
                        && *side == me.side
                        && c.combat
                        && db().normal_of(*card) == me.card
                        && let Some(p) = c.owner[me.side]
                        && let Some(m) = c.g.players[p].board.iter_mut().find(|m| m.eid == *eid)
                    {
                        m.counter = 1;
                    }
                }),
                persistent_listens: ev::DIED,
                on_sell: Some(|c, me| {
                    let card = db().normal_of(me.card);
                    let other = c.boards[me.side]
                        .iter()
                        .any(|m| m.eid != me.eid && db().normal_of(m.card) == card);
                    if !other && let Some(p) = c.player(me.side) {
                        p.effects.retain(|x| x.card != card);
                    }
                }),
                start_of_turn: Some(|c, me| {
                    let card = db().normal_of(me.card);
                    if let Some(p) = c.player(me.side)
                        && !p.effects.iter().any(|x| x.card == card)
                    {
                        p.effects
                            .push(crate::state::PlayerEffect { card, stacks: 1 });
                    }
                    let turn = c.g.turn;
                    let Some(m) = c.minion_mut(me.eid) else {
                        return;
                    };
                    let died = m.counter == 1;
                    m.counter = 0;
                    if !died && !m.mission_done && turn > 1 {
                        m.mission_done = true;
                        for _ in 0..me.g() {
                            give_triple_reward(c, me.side);
                        }
                    }
                }),
                ..E
            },
        ),
        // Mantid Queen (37.2): Venomous. Start of Combat: For each of your minion types, gain +5/+5
        // and a random Bonus Keyword (twice).
        (
            "BG22_402",
            Script {
                innate: Kw::VENOMOUS,
                start_of_combat: Some(|c, me| {
                    let races: Vec<Races> = c.boards[me.side]
                        .iter()
                        .filter(|m| m.alive())
                        .map(|m| m.races)
                        .collect();
                    let types = distinct_types_of(&races);
                    let reps = types * me.g();
                    for _ in 0..reps {
                        c.buff(me.eid, 5, 5);
                        give_random_bonus(c, me.eid);
                    }
                }),
                ..E
            },
        ),
        // Manasaber (37.2): Deathrattle: Summon two (four) 0/1 Cublings with Taunt.
        (
            "BG26_800",
            Script {
                deathrattle: Some(|c, me| {
                    for _ in 0..(2 * me.g()) {
                        let mut cub = c.new_minion(me.side, cid("BG26_800t"));
                        cub.set_stats(0, 1);
                        cub.give(Kw::TAUNT);
                        c.summon(me.side, me.pos, cub);
                    }
                }),
                ..E
            },
        ),
        // Monstrous Macaw (37.2, Tier 3 4/3): Rally: Trigger your left-most Deathrattle (except this minion's) (twice).
        (
            "BGS_078",
            Script {
                rally: Some(|c, me, _| {
                    let target = c.boards[me.side]
                        .iter()
                        .find(|m| {
                            m.eid != me.eid
                                && m.alive()
                                && (crate::script::minion_has(m, crate::script::Hook::Deathrattle)
                                    || !m.gained_dr.is_empty())
                        })
                        .map(|m| m.eid);
                    if let Some(t) = target {
                        for _ in 0..me.g() {
                            c.trigger_deathrattles(me.side, t);
                        }
                    }
                }),
                ..E
            },
        ),
        // Shadowdancer (37.2, Tier 4 4/3): Taunt. Deathrattle: Get 1 (2) Staff of Enrichment.
        (
            "BG32_891",
            Script {
                innate: Kw::TAUNT,
                deathrattle: Some(|c, me| give_n(c, me.side, "BG28_886", me.g() as usize)),
                ..E
            },
        ),
        // Dream Inquisitor (37.2, Tier 5 5/5): Whenever you cast a Tavern spell, deal 1 damage to
        // your hero and give your Demons +1/+1 (twice).
        (
            "BG32_892",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SpellCast { side, tavern: true, .. } if *side == me.side)
                    {
                        for _ in 0..me.g() {
                            c.hero_damage(me.side, 1);
                            buff_race(c, me.side, Races::DEMON, 1, 1);
                        }
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // Emerald Proto-Whelp (37.2, 0/3): At the end of your turn, gain +1/+1 (+2/+2).
        (
            "BG28_590",
            Script {
                end_of_turn: Some(|c, me| c.buff(me.eid, me.g(), me.g())),
                ..E
            },
        ),
        // Efficient Engineer (37.2, Tier 5): Activate (1): Trigger another friendly minion's end of turn effects (twice).
        (
            "BG31_301",
            Script {
                activate: Some((1, TargetSpec::FriendlyOther, |c, me, t| {
                    for _ in 0..me.g() {
                        c.run_minion_hook(me.side, t, |s| s.end_of_turn, 1, "end of turn");
                    }
                })),
                ..E
            },
        ),
        // Nether Drake (37.2, 4/12): At the end of your turn, give your Dragons +2/+2 and improve this.
        (
            "BG24_003",
            Script {
                end_of_turn: Some(|c, me| {
                    let step = 2 * me.g();
                    let cur = c.minion(me.eid).map_or(0, |m| m.counter);
                    let bonus = step + cur;
                    buff_race(c, me.side, Races::DRAGON, bonus, bonus);
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = m.counter.saturating_add(step);
                    }
                }),
                flags: flag::IMPROVES,
                ..E
            },
        ),
        // Ignition Specialist (37.2, Tier 5): At the end of your turn, get 2 (4) random Tavern spells.
        (
            "BG28_595",
            Script {
                end_of_turn: Some(|c, me| {
                    let tier = c.tier(me.side);
                    for _ in 0..(2 * me.g()) {
                        if let Some(s) = c.random_spell(|d| d.tier <= tier) {
                            c.give_card(me.side, s);
                        }
                    }
                }),
                ..E
            },
        ),
        // Gentle Djinni (37.2, Tier 5): Taunt. Deathrattle: Get 1 (2) random Elementals.
        (
            "BGS_121",
            Script {
                innate: Kw::TAUNT,
                deathrattle: Some(|c, me| {
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        if let Some(e) = c.random_minion(|d| {
                            d.races.intersects(Races::ELEMENTAL) && d.tier <= tier
                        }) {
                            c.give_card(me.side, e);
                        }
                    }
                }),
                ..E
            },
        ),
        // Divine Sparkbot (37.2, Tier 4 4/1): Taunt, Divine Shield. Deathrattle: Get 1 (2) Sanctify.
        (
            "BG33_809",
            Script {
                innate: Kw::TAUNT.union(Kw::DIVINE_SHIELD),
                deathrattle: Some(|c, me| give_n(c, me.side, "BG33_817", me.g() as usize)),
                ..E
            },
        ),
        // Junk Jouster (37.2, Tier 5 5/5): After you Magnetize a minion, give your minions +5/+5 (+10/+10).
        (
            "BG34_175",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Magnetized { side, .. } if *side == me.side) {
                        buff_all(c, me.side, 5 * me.g(), 5 * me.g());
                    }
                }),
                listens: ev::MAGNETIZED,
                ..E
            },
        ),
        // Primitive Painter (37.2, 3/7): After you play a card from Tier 3 or below, give your Murlocs +4/+4 (+8/+8).
        (
            "BG33_893",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::CardPlayed { side, card, .. } = *e
                        && side == me.side
                        && db().get(card).tier <= 3
                    {
                        buff_race(c, me.side, Races::MURLOC, 4 * me.g(), 4 * me.g());
                    }
                }),
                listens: ev::CARD_PLAYED,
                ..E
            },
        ),
        // Peggy Sturdybone (37.2, 2/2): Whenever a card is added to your hand, give another friendly Pirate +2/+2 (twice).
        (
            "BG25_032",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::CardAdded { side, .. } if *side == me.side) {
                        for _ in 0..me.g() {
                            let cands = c.friendly_where(me.side, |m| {
                                m.eid != me.eid && m.races.intersects(Races::PIRATE)
                            });
                            if let Some(&t) = c.g.rng.pick(&cands) {
                                c.buff(t, 2, 2);
                            }
                        }
                    }
                }),
                listens: ev::CARD_ADDED,
                ..E
            },
        ),
        // Wizened Captain (37.2, Tier 6 6/6): Whenever you cast a Tavern spell, give your Pirates +3/+2 (twice).
        (
            "BG33_826",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SpellCast { side, tavern: true, .. } if *side == me.side)
                    {
                        for _ in 0..me.g() {
                            buff_race(c, me.side, Races::PIRATE, 3, 2);
                        }
                    }
                }),
                listens: ev::SPELL_CAST,
                ..E
            },
        ),
        // Bloodsnout Warlord (37.2): Whenever a friendly Rally minion attacks, this plays 3 (6) Blood Gems on all your minions.
        (
            "BG33_884",
            Script {
                on_event: Some(|c, me, e| {
                    if let Event::Attacks { side, attacker, .. } = *e
                        && side == me.side
                        && c.minion(attacker).is_some_and(|m| {
                            crate::script::minion_has(m, crate::script::Hook::Rally)
                        })
                    {
                        for t in c.friendly(me.side) {
                            for _ in 0..(3 * me.g()) {
                                c.play_gem(me.side, t);
                            }
                        }
                    }
                }),
                listens: ev::ATTACKS,
                ..E
            },
        ),
        // Thundering Abomination (37.2, Tier 5): Whenever you summon an Undead, gain +2/+2 (+4/+4)
        // permanently (+6/+6 / +12/+12 if it doesn't fit!).
        (
            "BG30_124",
            Script {
                on_event: Some(|c, me, e| match *e {
                    Event::Summoned { side, eid }
                        if side == me.side
                            && eid != me.eid
                            && c.minion(eid)
                                .is_some_and(|m| m.races.intersects(Races::UNDEAD)) =>
                    {
                        c.buff_perm(me.side, me.eid, 2 * me.g(), 2 * me.g());
                    }
                    Event::SummonOverflow { side, races, .. }
                        if side == me.side && races.intersects(Races::UNDEAD) =>
                    {
                        c.buff_perm(me.side, me.eid, 6 * me.g(), 6 * me.g());
                    }
                    _ => {}
                }),
                listens: ev::SUMMONED | ev::SUMMON_OVERFLOW,
                ..E
            },
        ),
        // Catacomb Crasher (37.2, Tier 6): Whenever you would summon an excess minion, give your minions +2/+2 (+4/+4) permanently.
        (
            "BG30_129",
            Script {
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SummonOverflow { side, .. } if *side == me.side) {
                        for t in c.friendly(me.side) {
                            c.buff_perm(me.side, t, 2 * me.g(), 2 * me.g());
                        }
                    }
                }),
                listens: ev::SUMMON_OVERFLOW,
                ..E
            },
        ),
        // Timewarped Goldrinn (37.2, [1 Cost] 12/12): Deathrattle: Cast Goldrinn's Blessing twice (four times).
        (
            "BG34_Giant_362",
            Script {
                deathrattle: Some(|c, me| {
                    for _ in 0..(2 * me.g()) {
                        c.cast_spell(me.side, cid("BG37_320"), 0, 0, 0);
                    }
                }),
                ..E
            },
        ),
    ]
}
