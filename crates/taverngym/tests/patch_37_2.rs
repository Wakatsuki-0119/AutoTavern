//! Patch 37.2 (Battlegrounds Season 15: Warped Empire) regression tests.

use taverngym::actions::Action;
use taverngym::cards::{cid, db};
use taverngym::state::{DeityState, Minion, Pending};
use taverngym::types::{Kw, PlayerId, Races};
use taverngym::{Game, RulesConfig};

fn game(seed: u64) -> Game {
    let cfg = RulesConfig {
        aberration_forced: true,
        ..RulesConfig::default()
    };
    let mut g = Game::new(seed, cfg);
    for p in 0..8 {
        g.apply(p, Action::Choose(0)).unwrap();
    }
    assert_eq!(g.turn, 1);
    for p in 0..8 {
        g.players[p].hero = Some(cid("TB_BaconShop_HERO_34"));
        g.players[p].pending.clear();
        g.players[p].hand.clear();
        g.players[p].stats = Default::default();
        g.players[p].effects.clear();
        g.players[p].quests.clear();
        g.players[p].counters.clear();
        g.players[p].max_gold_bonus = 0;
        g.players[p].skipping = false;
        g.players[p].board.clear();
        g.players[p].powers.clear();
        g.players[p].set_hero_power(0, cid("TB_BaconShop_HP_035"));
    }
    g
}

fn minion(g: &mut Game, p: PlayerId, id: &str) -> Minion {
    g.with_recruit(p, |c| c.new_minion(0, cid(id)))
}

#[test]
fn patch_37_2_defaults_and_carddb_integrity() {
    let cfg = RulesConfig::default();
    assert!(
        cfg.timewarp_enabled,
        "Timewarped Tavern should be on in 37.2"
    );
    assert_eq!(
        cfg.lesser_trinket_turn, 0,
        "Global Lesser Trinkets off in 37.2"
    );
    assert_eq!(
        cfg.greater_trinket_turn, 0,
        "Global Greater Trinkets off in 37.2"
    );
    assert_eq!(
        cfg.dark_gift_unlock_turn, 0,
        "Global Dark Gifts off in 37.2"
    );
    assert_eq!(cfg.dark_gift_uses, 0);
    assert!(!cfg.resilient_reduces_cleave);

    // Kw::BONUS replaced STEALTH with RESILIENT
    assert!(Kw::BONUS.contains(&Kw::RESILIENT));
    assert!(!Kw::BONUS.contains(&Kw::STEALTH));

    // Card table size and 37.2 additions
    assert!(db().len() >= 4284);
    assert_eq!(db().get(cid("BGFYM_009")).name, "N'Zoth");
    assert_eq!(db().get(cid("BG36_305")).name, "Growing Ooze");
    assert_eq!(db().get(cid("BG37_HERO_301")).name, "Eternus");
    assert_eq!(
        db().get(cid("BG37_HERO_300")).name,
        "Vanessa the Ringleader"
    );

    // Dark Paradox rotated out -> paradox is None in 37.2 lobbies
    let g = Game::new(42, RulesConfig::default());
    assert!(g.paradox.is_none());
}

#[test]
fn resilient_halves_attack_damage_when_attacked_only() {
    let mut g = game(10);
    // Side 0: 5/10 attacker (no Resilient). Side 1: 4/10 defender with Resilient.
    // Side 0 has 2 minions so Side 0 attacks first deterministically.
    let mut a1 = minion(&mut g, 0, "BG25_001"); // Risen Rider (strip Taunt/Reborn)
    a1.remove(Kw::TAUNT.union(Kw::REBORN));
    a1.set_stats(5, 10);
    let mut a2 = minion(&mut g, 0, "BG25_001");
    a2.remove(Kw::TAUNT.union(Kw::REBORN));
    a2.set_stats(0, 100); // never attacks, only ensures side 0 goes first
    g.players[0].board = vec![a1, a2];

    let mut d1 = minion(&mut g, 1, "BG25_001");
    d1.remove(Kw::TAUNT.union(Kw::REBORN));
    d1.set_stats(4, 10);
    d1.give(Kw::RESILIENT);
    g.players[1].board = vec![d1];

    // Step 1: a1 (5/10) attacks d1 (4/10, Resilient)
    //   d1 takes (5 + 1) / 2 = 3 damage -> 4/7
    //   a1 takes 4 damage (full) -> 5/6
    // Step 2: d1 (4/7, Resilient) attacks a1 (5/6) or a2 (0/100)
    //   If d1 attacks a1: d1 is INITIATING, so Resilient does NOT apply -> d1 takes full 5 -> 4/2.
    // To test cleanly in a single attack exchange, give d1 4/4 (takes 3 from 5 Atk -> survives at 1 HP)
    // vs without Resilient it would die to 5 Atk!
    g.players[1].board[0].set_stats(4, 4);
    g.players[0].board[0].set_stats(5, 4); // dies to 4 Atk counterattack, leaving d1 alive at 4/1!
    g.players[0].board[1].set_stats(0, 1); // dies on next turn
    let out = g.simulate_combat(0, Some(1), None);
    assert_eq!(
        out.winner, 1,
        "Resilient 4/4 should survive 5 attack (taking ceil(5/2)=3) and win"
    );

    // Now test initiating attack: Resilient attacker attacking a 5/10 defender takes FULL 5 damage and dies.
    let mut g2 = game(11);
    let mut atk = minion(&mut g2, 0, "BG25_001");
    atk.remove(Kw::TAUNT.union(Kw::REBORN));
    atk.set_stats(1, 4);
    atk.give(Kw::RESILIENT);
    let mut filler = minion(&mut g2, 0, "BG25_001");
    filler.remove(Kw::TAUNT.union(Kw::REBORN));
    filler.set_stats(0, 1);
    g2.players[0].board = vec![atk, filler];

    let mut def = minion(&mut g2, 1, "BG25_001");
    def.remove(Kw::TAUNT.union(Kw::REBORN));
    def.set_stats(5, 10);
    g2.players[1].board = vec![def];

    let out2 = g2.simulate_combat(0, Some(1), None);
    assert_eq!(
        out2.winner, 1,
        "Resilient attacker (1/4) attacking 5/10 takes full 5 damage (not halved) and dies"
    );
}

#[test]
fn cleave_venomous_does_not_kill_adjacent_minion() {
    let mut g = game(12);
    // Side 0: 1/1 Cleave + Venomous attacker + 0/1 filler so side 0 attacks first.
    let mut attacker = minion(&mut g, 0, "BG34_Giant_680"); // Timewarped Collector (Cleave)
    attacker.set_stats(1, 1);
    attacker.give(Kw::VENOMOUS);
    let mut filler = minion(&mut g, 0, "BG25_001");
    filler.remove(Kw::TAUNT.union(Kw::REBORN));
    filler.set_stats(0, 1);
    g.players[0].board = vec![attacker, filler];

    // Side 1: 1/50 Taunt (primary target -> Venomous kills it) next to 2/50 non-Taunt (splash -> takes 1 dmg, lives at 2/49!)
    let mut primary = minion(&mut g, 1, "BG25_001");
    primary.remove(Kw::REBORN);
    primary.give(Kw::TAUNT);
    primary.set_stats(1, 50);
    let mut adj = minion(&mut g, 1, "BG25_001");
    adj.remove(Kw::TAUNT.union(Kw::REBORN));
    adj.set_stats(2, 50);
    g.players[1].board = vec![primary, adj];

    let out = g.simulate_combat(0, Some(1), None);
    assert_eq!(
        out.winner, 1,
        "Adjacent 2/50 minion must NOT be Venomous-killed by Cleave splash"
    );
}

#[test]
fn nzoth_deity_awakens_after_three_aberration_deaths_at_last_death_pos() {
    let mut g = game(13);
    // Configure side 0 with N'Zoth Deity (1/1, Taunt, awakens after 3 Aberrations die)
    g.deity = Some(cid("BGFYM_009"));
    g.players[0].deity = Some(DeityState {
        card: cid("BGFYM_009"),
        atk: 1,
        hp: 1,
        golden: false,
        reborn: false,
    });
    // Put 3 Aberrations (1/1 Tentacles) on side 0 + 1 non-Aberration 1/50 anchor at slot 0.
    let mut anchor = minion(&mut g, 0, "BG25_001");
    anchor.remove(Kw::TAUNT.union(Kw::REBORN));
    anchor.set_stats(0, 50);
    let mut ab1 = minion(&mut g, 0, "BGFYM_002t");
    ab1.set_stats(1, 1);
    ab1.give(Kw::TAUNT);
    let mut ab2 = minion(&mut g, 0, "BGFYM_002t");
    ab2.set_stats(1, 1);
    ab2.give(Kw::TAUNT);
    let mut ab3 = minion(&mut g, 0, "BGFYM_002t");
    ab3.set_stats(1, 1);
    ab3.give(Kw::TAUNT);
    g.players[0].board = vec![anchor, ab1, ab2, ab3];

    // Opponent: 10/100 vanilla
    let mut opp = minion(&mut g, 1, "BG25_001");
    opp.remove(Kw::TAUNT.union(Kw::REBORN));
    opp.set_stats(10, 100);
    g.players[1].board = vec![opp];

    g.cfg.record_log = true;
    g.log.clear();
    let _out = g.simulate_combat(0, Some(1), None);
    assert!(
        g.log.iter().any(|l| l.contains("N'Zoth")),
        "N'Zoth Deity should awaken after 3 friendly Aberrations die; log: {:?}",
        g.log
    );
}

#[test]
fn growing_ooze_cannot_triple_and_scales_on_discard() {
    let mut g = game(14);
    g.players[0].deity = Some(DeityState {
        card: cid("BGFYM_009"),
        atk: 1,
        hp: 1,
        golden: false,
        reborn: false,
    });
    let mut board_m = minion(&mut g, 0, "BG25_001");
    board_m.set_stats(2, 2);
    g.players[0].board = vec![board_m];

    // Add 3 Growing Oozes to hand -> must NOT triple!
    g.with_recruit(0, |c| {
        for _ in 0..3 {
            c.give_card(0, cid("BG36_305"));
        }
    });
    assert_eq!(
        g.players[0].hand.len(),
        3,
        "Growing Ooze must not triple when holding 3 copies"
    );
    assert!(
        g.players[0]
            .hand
            .iter()
            .all(|h| h.item.as_minion().is_some_and(|m| !m.golden))
    );

    // Discard first Growing Ooze -> board +2/+1, Deity +2/+1
    let hid1 = g.players[0].hand[0].hid;
    g.with_recruit(0, |c| {
        taverngym::recruit::discard_card(c, 0, hid1);
    });
    assert_eq!(
        (g.players[0].board[0].atk, g.players[0].board[0].hp),
        (4, 3)
    );
    let d = g.players[0].deity.as_ref().unwrap();
    assert_eq!((d.atk, d.hp), (3, 2));

    // Discard second Growing Ooze -> improved to +4/+2 -> board 8/5, Deity 7/4
    let hid2 = g.players[0].hand[0].hid;
    g.with_recruit(0, |c| {
        taverngym::recruit::discard_card(c, 0, hid2);
    });
    assert_eq!(
        (g.players[0].board[0].atk, g.players[0].board[0].hp),
        (8, 5)
    );
    let d2 = g.players[0].deity.as_ref().unwrap();
    assert_eq!((d2.atk, d2.hp), (7, 4));
}

#[test]
fn elemental_invocations_and_command_the_elements() {
    let mut g = game(15);
    let mut elem = minion(&mut g, 0, "BGS_121"); // Gentle Djinni (Elemental)
    elem.remove(Kw::TAUNT);
    elem.set_stats(1, 1);
    let mut beast = minion(&mut g, 0, "BG26_800"); // Manasaber (Beast)
    beast.set_stats(1, 1);
    let elem_eid = elem.eid;
    let beast_eid = beast.eid;
    g.players[0].board = vec![elem, beast];

    // Command the Elements gives all 4 Elemental Invocations
    g.with_recruit(0, |c| {
        c.you_cast(0, cid("BG37_894"), 0, 0, 0);
    });
    assert_eq!(g.players[0].hand.len(), 4);

    // Invocation of Water (+6/+6, Divine Shield until next turn if Elemental)
    g.with_recruit(0, |c| {
        c.you_cast(0, cid("BG37_890"), 0, elem_eid, 0);
        c.you_cast(0, cid("BG37_890"), 0, beast_eid, 0);
    });
    assert_eq!(
        (g.players[0].board[0].atk, g.players[0].board[0].hp),
        (7, 7)
    );
    assert!(g.players[0].board[0].has(Kw::DIVINE_SHIELD));
    assert!(g.players[0].board[0].temp_kw.has(Kw::DIVINE_SHIELD));
    assert_eq!(
        (g.players[0].board[1].atk, g.players[0].board[1].hp),
        (7, 7)
    );
    assert!(
        !g.players[0].board[1].has(Kw::DIVINE_SHIELD),
        "Non-Elemental must not gain keyword from Invocation"
    );
}

#[test]
fn vanessa_and_mukla_hero_powers_37_2() {
    let mut g = game(16);
    // Vanessa: Strategic Edge (2 Gold) discovers Tier (1 + minions_bought_turn).min(6)
    g.players[0].set_hero_power(0, cid("BG37_HERO_300p"));
    g.players[0].gold = 10;
    g.players[0].stats.minions_bought_turn = 3; // -> Tier 4 Discover!
    g.apply(0, Action::HeroPower(0)).unwrap();
    let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
        panic!("Vanessa Hero Power must open a Discover");
    };
    assert!(!options.is_empty());
    for opt in options {
        let tier = db().get(opt.card()).tier;
        assert_eq!(tier, 4, "Expected Tier 4 Discover after 3 minions bought");
    }
    g.players[0].pending.clear();

    // King Mukla (Passive): start_of_turn gives Mukla 2 Tavern Dish Bananas and others 1.
    g.players[1].set_hero_power(0, cid("TB_BaconShop_HP_038"));
    for p in 0..8 {
        g.players[p].hand.clear();
    }
    for p in 0..8 {
        g.apply(p, Action::EndTurn).unwrap();
    }
    assert_eq!(g.turn, 2);
    assert_eq!(
        g.players[1]
            .hand
            .iter()
            .filter(|h| h.item.card() == cid("BG28_897"))
            .count(),
        2,
        "Mukla should receive 2 Tavern Dish Bananas at start of turn"
    );
    assert_eq!(
        g.players[0]
            .hand
            .iter()
            .filter(|h| h.item.card() == cid("BG28_897"))
            .count(),
        1,
        "Other alive players should receive 1 Tavern Dish Banana"
    );
}

#[test]
fn eternus_turn_1_major_timewarp_and_45_gold_lock() {
    let mut g = Game::new(
        17,
        RulesConfig {
            guaranteed_heroes: vec!["BG37_HERO_301".to_string()],
            ..RulesConfig::default()
        },
    );
    // Find which seat was offered Eternus and pick Eternus
    let mut eternus_seat = None;
    for p in 0..8 {
        let pick = if let Some(Pending::HeroSelect { options }) = g.players[p].pending.last() {
            if let Some(i) = options.iter().position(|c| *c == cid("BG37_HERO_301")) {
                eternus_seat = Some(p);
                i
            } else {
                0
            }
        } else {
            0
        };
        g.apply(p, Action::Choose(pick)).unwrap();
    }
    let ep = eternus_seat.expect("Eternus should be offered when guaranteed");
    assert_eq!(g.turn, 1);
    assert!(g.players[ep].skipping, "Eternus skips Turn 1");
    let Some(Pending::Timewarp {
        options,
        chronum,
        major,
    }) = g.players[ep].pending.last()
    else {
        panic!("Eternus must open Major Timewarp on Turn 1");
    };
    assert!(*major, "Eternus Turn 1 Timewarp must be Major");
    assert!(*chronum >= 2);
    // Buy an affordable non-CAST_ON_BUY option
    let buy_idx = options
        .iter()
        .position(|(it, cost)| {
            *cost <= *chronum
                && !taverngym::script::script(it.card())
                    .is_some_and(|s| s.flags & taverngym::script::flag::CAST_ON_BUY != 0)
        })
        .expect("Should have an affordable Major Timewarp card");
    g.apply(ep, Action::Choose(buy_idx)).unwrap();
    assert!(!g.players[ep].hand.is_empty());
    assert!(
        g.players[ep].hand[0].locked > 0,
        "Card bought on Eternus Turn 1 must be locked until 45 Gold spent"
    );
}

#[test]
fn goldrinn_and_blessing_apply_permanent_beast_aura() {
    let mut g = game(18);
    // Cast Goldrinn's Blessing (+1/+1 this game)
    g.with_recruit(0, |c| {
        c.you_cast(0, cid("BG37_320"), 0, 0, 0);
    });
    assert_eq!(g.players[0].stats.beast_atk, 1);
    assert_eq!(g.players[0].stats.beast_hp, 1);

    // Newly created Beast immediately gets the +1/+1 aura
    let base_manasaber = db().get(cid("BG26_800"));
    let m = minion(&mut g, 0, "BG26_800");
    assert_eq!(m.atk, base_manasaber.atk + 1);
    assert_eq!(m.hp, base_manasaber.hp + 1);

    // Timewarped Goldrinn Deathrattle casts Goldrinn's Blessing twice (+2/+2)
    let mut twg = minion(&mut g, 0, "BG34_Giant_362");
    let twg_eid = twg.eid;
    twg.set_stats(12, 12);
    g.players[0].board = vec![twg];
    g.with_recruit(0, |c| {
        c.trigger_deathrattles(0, twg_eid);
    });
    assert_eq!(g.players[0].stats.beast_atk, 3);
    assert_eq!(g.players[0].stats.beast_hp, 3);
}

#[test]
fn changed_timewarp_scripts_37_2() {
    let mut g = game(19);
    // Timewarped Tipper: Activate (1): +1 max Gold
    let tipper = minion(&mut g, 0, "BG34_Giant_604");
    g.players[0].board = vec![tipper];
    g.players[0].gold = 5;
    let before_max = g.players[0].max_gold_bonus;
    g.apply(0, Action::Activate(0)).unwrap();
    assert_eq!(g.players[0].gold, 4);
    assert_eq!(g.players[0].max_gold_bonus, before_max + 1);

    // Timewarped Bloodbinder: Activate (0): get 5 Blood Gems (count as Tavern spells)
    let binder = minion(&mut g, 0, "BG34_PreMadeChamp_076");
    g.players[0].board = vec![binder];
    g.players[0].hand.clear();
    g.apply(0, Action::Activate(0)).unwrap();
    assert_eq!(g.players[0].hand.len(), 5);

    // Timewarped Lubber: Tavern spells give an extra +2/+2
    let lubber = minion(&mut g, 0, "BG34_Giant_066");
    g.players[0].board = vec![lubber];
    let (ea, eh) = g.with_recruit(0, |c| c.spell_extra(0));
    assert_eq!((ea, eh), (2, 2));

    // Timewarped Nalaa: All type, EOT +3/+3 * (1 + tavern_spells_cast_turn)
    assert_eq!(db().get(cid("BG34_Giant_205")).races, Races::ALL);
    let mut nalaa = minion(&mut g, 0, "BG34_Giant_205");
    nalaa.set_stats(13, 13);
    g.players[0].board = vec![nalaa];
    g.players[0].stats.tavern_spells_cast_turn = 2; // -> +3*(1+2) = +9/+9
    g.with_recruit(0, |c| {
        let eid = c.boards[0][0].eid;
        c.run_minion_hook(0, eid, |s| s.end_of_turn, 1, "end of turn");
    });
    assert_eq!(
        (g.players[0].board[0].atk, g.players[0].board[0].hp),
        (22, 22)
    );
}

#[test]
fn patch_37_2_phase2_pool_coverage() {
    use taverngym::script::implemented;
    let d = db();

    let mut unimpl_minions = vec![];
    let mut unimpl_spells = vec![];
    let mut unimpl_tw_minor = vec![];
    let mut unimpl_tw_major = vec![];

    for c in d.iter() {
        if c.normal.is_some() {
            continue;
        }
        if c.pools.minion && !implemented(c.cid) {
            unimpl_minions.push(format!("{} ({})", c.id, c.name));
        }
        if c.pools.spell && !implemented(c.cid) {
            unimpl_spells.push(format!("{} ({})", c.id, c.name));
        }
        if c.pools.timewarp && c.tier == 3 && !implemented(c.cid) {
            unimpl_tw_minor.push(format!("{} ({})", c.id, c.name));
        }
        if c.pools.timewarp && c.tier == 5 && !implemented(c.cid) {
            unimpl_tw_major.push(format!("{} ({})", c.id, c.name));
        }
    }

    assert!(
        unimpl_minions.is_empty(),
        "All 37.2.0.258741 regular pool minions must be implemented: {unimpl_minions:?}"
    );
    assert!(
        unimpl_spells.is_empty(),
        "Unimplemented 37.2 Tavern spells: {unimpl_spells:?}"
    );
    assert!(
        unimpl_tw_minor.is_empty(),
        "Unimplemented 37.2 Minor Timewarp cards: {unimpl_tw_minor:?}"
    );
    assert_eq!(
        unimpl_tw_major,
        vec!["BG34_Treasure_966 (Timewarped Thief)"],
        "Only Timewarped Thief (cross-game 'warband last game', intentionally omitted upstream) may be unimplemented in 37.2 Major Timewarp"
    );
}

#[test]
fn phase2_missions_and_returning_minions() {
    let mut g = game(20);

    // Ancestral Automaton: +2/+4 per other Automaton summoned this game (wherever it is).
    let a1 = minion(&mut g, 0, "BG_TTN_401");
    g.players[0].board = vec![a1];
    g.with_recruit(0, |c| {
        c.summon_card(0, 1, cid("BG_TTN_401"), 1);
    });
    assert_eq!(g.players[0].stats.automatons_summoned, 1);
    // Ancestral Automaton: 3/4 base + +3/+2 per other Automaton summoned this game -> 6/6 with 1 summoned.
    let a_new = minion(&mut g, 0, "BG_TTN_401");
    assert_eq!(
        (a_new.atk, a_new.hp),
        (6, 6),
        "Ancestral Automaton should scale +3/+2 with automatons_summoned"
    );

    // Patron Gatherer: Mission: Fill your warband to give your minions +2/+1 permanently.
    let mut g2 = game(21);
    let pg = minion(&mut g2, 0, "BG37_400");
    let base_pg = (pg.atk, pg.hp);
    g2.players[0].board = vec![pg];
    g2.with_recruit(0, |c| {
        c.summon_card(0, 1, cid("BGFYM_002t"), 6); // fills board to 7!
    });
    assert!(g2.players[0].board[0].mission_done);
    assert_eq!(
        (g2.players[0].board[0].atk, g2.players[0].board[0].hp),
        (base_pg.0 + 2, base_pg.1 + 1)
    );

    // Timewarped Muscle-o-Tron: Mission: Magnetize 3 Mechs to this to double its stats.
    let mut g3 = game(22);
    let mut mot = minion(&mut g3, 0, "BG37_170");
    let mot_eid = mot.eid;
    mot.set_stats(4, 4);
    g3.players[0].board = vec![mot];
    for _ in 0..3 {
        let mut mag = minion(&mut g3, 0, "BG31_171t"); // Magnetic Satellite
        mag.set_stats(2, 2);
        g3.with_recruit(0, |c| {
            taverngym::recruit::magnetize_onto(c, 0, mot_eid, mag);
        });
    }
    assert!(g3.players[0].board[0].mission_done);
    // 4/4 + 3*(2/2) = 10/10, then doubled on 3rd Magnetize -> 20/20!
    assert_eq!(
        (g3.players[0].board[0].atk, g3.players[0].board[0].hp),
        (20, 20)
    );
}

#[test]
fn phase2_new_minions_and_shop_hooks() {
    let mut g = game(23);

    // Cut-rate Crewman costs 2 Gold in the Tavern.
    let crew = minion(&mut g, 0, "BG37_238");
    g.players[0].shop = vec![taverngym::state::ShopSlot {
        sid: crew.eid,
        item: taverngym::state::Item::Minion(crew),
        frozen: false,
        price: None,
        kept: false,
        filled: false,
    }];
    assert_eq!(g.slot_price(0, 0).unwrap().0, 2);

    // Pain Promoter scales +1/+2 for each hero damage taken this game.
    g.with_recruit(0, |c| {
        c.hero_damage(0, 5);
    });
    assert_eq!(g.players[0].stats.damage_taken_total, 5);
    let pp = minion(&mut g, 0, "BG37_007");
    let base_pp = db().get(cid("BG37_007"));
    assert_eq!((pp.atk, pp.hp), (base_pp.atk + 5, base_pp.hp + 10));

    // Future Fighter (BG37_009): EOT reduces the cost of the next Battlecry minion by 1.
    let ff = minion(&mut g, 0, "BG37_009");
    let ff_eid = ff.eid;
    g.players[0].board = vec![ff];
    g.with_recruit(0, |c| {
        c.run_minion_hook(0, ff_eid, |s| s.end_of_turn, 1, "end of turn");
    });
    assert_eq!(g.players[0].stats.battlecry_discount_next, 1);
    let bc_m = minion(&mut g, 0, "BG24_009"); // Picky Eater (Battlecry)
    g.players[0].shop = vec![taverngym::state::ShopSlot {
        sid: bc_m.eid,
        item: taverngym::state::Item::Minion(bc_m),
        frozen: false,
        price: None,
        kept: false,
        filled: false,
    }];
    assert_eq!(g.slot_price(0, 0).unwrap().0, 2);

    // Squirky (BG37_862): Activate (0): Choose a stat Tavern spell in hand -> +3/+3 extra.
    g.players[0].hand.clear();
    g.with_recruit(0, |c| {
        c.give_card(0, cid("BG28_897")); // Tavern Dish Banana (+2/+2)
    });
    let mut sq = minion(&mut g, 0, "BG37_862");
    sq.set_stats(4, 4);
    g.players[0].board = vec![sq];
    g.apply(0, Action::Activate(0)).unwrap();
    if matches!(g.players[0].pending.last(), Some(Pending::Target { .. })) {
        g.apply(0, Action::Choose(0)).unwrap();
    }
    assert_eq!(g.players[0].hand[0].spell_bonus, 3);
    // Casting that Banana on Squirky should give +(2+3)/+(2+3) = +5/+5 -> 9/9!
    g.apply(0, Action::Play { hand: 0, pos: 0 }).unwrap();
    if matches!(g.players[0].pending.last(), Some(Pending::Target { .. })) {
        g.apply(0, Action::Choose(0)).unwrap();
    }
    assert_eq!(
        (g.players[0].board[0].atk, g.players[0].board[0].hp),
        (9, 9)
    );
}

#[test]
fn phase2_minor_timewarp_cards() {
    let mut g = game(24);
    g.players[0].deity = Some(DeityState {
        card: cid("BGFYM_009"),
        atk: 1,
        hp: 1,
        golden: false,
        reborn: false,
    });

    // Timewarped Piggy Bank improves in hand each turn (+1 Gold per turn).
    g.with_recruit(0, |c| {
        c.give_card(0, cid("BG37_Giant_880"));
    });
    let piggy_data_0 = match g.players[0].hand[0].item {
        taverngym::state::Item::Spell { data, .. } => data,
        _ => panic!("expected spell"),
    };
    assert_eq!(piggy_data_0, 0);
    for p in 0..8 {
        g.apply(p, Action::EndTurn).unwrap();
    }
    let piggy_data_1 = match g.players[0].hand[0].item {
        taverngym::state::Item::Spell { data, .. } => data,
        _ => panic!("expected spell"),
    };
    assert_eq!(piggy_data_1, 1);
    let shown_piggy = g.with_recruit(0, |c| {
        let sh = taverngym::script::Shown {
            side: 0,
            card: cid("BG37_Giant_880"),
            golden: false,
            minion: None,
            data: piggy_data_1,
        };
        taverngym::debug::live_text(c, &sh)
    });
    assert_eq!(
        shown_piggy.as_ref().map(|t| t.0.as_str()),
        Some("Gain 3 Gold. (Improves each turn!)")
    );

    // Timewarped Soldier mirrors stat gains to Deity.
    let mut soldier = minion(&mut g, 0, "BG37_Giant_521");
    let soldier_eid = soldier.eid;
    soldier.set_stats(4, 6);
    g.players[0].board = vec![soldier];
    g.with_recruit(0, |c| {
        c.buff(soldier_eid, 3, 5);
    });
    let d = g.players[0].deity.as_ref().unwrap();
    assert_eq!((d.atk, d.hp), (4, 6));

    // Timewarped Tumor gains discarded minion's stats & Bonus Keywords; Timewarped Duke scales +4/+4 per discard.
    let mut tumor = minion(&mut g, 0, "BG37_Giant_525");
    tumor.set_stats(2, 8);
    g.players[0].board = vec![tumor];
    g.players[0].hand.clear();
    let mut victim = minion(&mut g, 0, "BG25_001");
    victim.set_stats(5, 7);
    victim.give(Kw::RESILIENT);
    let v_hid = g
        .with_recruit(0, |c| {
            c.add_to_hand(0, taverngym::state::Item::Minion(victim))
        })
        .unwrap();
    g.with_recruit(0, |c| {
        taverngym::recruit::discard_card(c, 0, v_hid);
    });
    assert_eq!(
        (g.players[0].board[0].atk, g.players[0].board[0].hp),
        (7, 15)
    );
    assert!(g.players[0].board[0].has(Kw::RESILIENT));
    let duke = minion(&mut g, 0, "BG37_Giant_523");
    assert_eq!((duke.atk, duke.hp), (8, 8)); // 4/4 base + 4/4 from 1 discard

    // Timewarped Reflector casts Tavern spell on minion to the left without infinite recursion.
    let mut left = minion(&mut g, 0, "BG25_001");
    left.set_stats(2, 2);
    let mut right = minion(&mut g, 0, "BG25_001");
    right.set_stats(2, 2);
    let right_eid = right.eid;
    let refl = minion(&mut g, 0, "BG37_Giant_896");
    g.players[0].board = vec![left, right, refl];
    g.with_recruit(0, |c| {
        c.you_cast(0, cid("BG28_897"), 0, right_eid, 0); // +2/+2 Banana on right
    });
    assert_eq!(
        (g.players[0].board[1].atk, g.players[0].board[1].hp),
        (4, 4)
    );
    assert_eq!(
        (g.players[0].board[0].atk, g.players[0].board[0].hp),
        (4, 4)
    );
}

#[test]
fn phase2_major_timewarp_cards() {
    // 1. Timewarped Hardlight + Timewarped Mecherel + Timewarped Bubblebot in combat
    let mut g = game(25);
    let mut shield_bot = minion(&mut g, 0, "BG37_176"); // Timewarped Hardlight (7/7 DS)
    shield_bot.set_stats(7, 7);
    let mut bubble = minion(&mut g, 0, "BG37_Giant_172"); // Timewarped Bubblebot (3/8)
    bubble.set_stats(3, 8);
    let mut mecherel = minion(&mut g, 0, "BG37_181"); // Timewarped Mecherel (12/5 DS)
    mecherel.set_stats(12, 5);
    g.players[0].board = vec![shield_bot, bubble, mecherel];

    let mut enemy = minion(&mut g, 1, "BG25_001");
    enemy.remove(Kw::TAUNT.union(Kw::REBORN));
    enemy.set_stats(10, 100);
    g.players[1].board = vec![enemy];

    // Bubblebot gives adjacent Hardlight & Mecherel +2 shield hits (total 3 hits each),
    // Hardlight gains +10 Atk each time a friendly shield blocks 10 dmg -> easily kills 10/100!
    let out = g.simulate_combat(0, Some(1), None);
    assert_eq!(
        out.winner, 0,
        "Hardlight + Bubblebot + Mecherel should crush a single 10/100"
    );

    // 2. Timewarped Story gives all 6 Bonus Keywords (including Resilient, excluding Stealth).
    let mut g2 = game(26);
    let mut target = minion(&mut g2, 0, "BG25_001");
    target.remove(Kw::TAUNT.union(Kw::REBORN));
    let t_eid = target.eid;
    g2.players[0].board = vec![target];
    g2.with_recruit(0, |c| {
        c.you_cast(0, cid("BG37_Giant_889"), 0, t_eid, 0);
    });
    for k in Kw::BONUS {
        assert!(
            g2.players[0].board[0].has(k),
            "Timewarped Story must grant Bonus Keyword {k:?}"
        );
    }
    assert!(
        !g2.players[0].board[0].has(Kw::STEALTH),
        "Stealth rotated out of Bonus Keywords in 37.2"
    );

    // 3. Timewarped Concierge & Timewarped Future Fighter discounts + Timewarped Mirror Mage filter.
    let mut g3 = game(27);
    let conc = minion(&mut g3, 0, "BG37_Giant_231"); // Stat spells cost 1 less
    let ff = minion(&mut g3, 0, "BG37_Giant_402"); // Battlecry minions cost 1 less
    let mm = minion(&mut g3, 0, "BG37_Giant_826"); // Mirror Mage
    let regular = minion(&mut g3, 0, "BG25_001"); // Only non-Timewarped minion on board
    g3.players[0].board = vec![conc, ff, mm, regular];
    let bc_shop = minion(&mut g3, 0, "BG24_009"); // Battlecry
    g3.players[0].shop = vec![
        taverngym::state::ShopSlot {
            sid: 999001,
            item: taverngym::state::Item::spell(cid("BG28_897")), // Banana (stat spell)
            frozen: false,
            price: None,
            kept: false,
            filled: false,
        },
        taverngym::state::ShopSlot {
            sid: bc_shop.eid,
            item: taverngym::state::Item::Minion(bc_shop),
            frozen: false,
            price: None,
            kept: false,
            filled: false,
        },
    ];
    let base_banana_cost = db().get(cid("BG28_897")).cost;
    assert_eq!(
        g3.slot_price(0, 0).unwrap().0,
        (base_banana_cost - 1).max(0)
    );
    assert_eq!(g3.slot_price(0, 1).unwrap().0, 2);

    // Activate Mirror Mage (index 2): MUST copy BG25_001 (never Timewarped minions).
    g3.players[0].hand.clear();
    g3.apply(0, Action::Activate(2)).unwrap();
    assert_eq!(g3.players[0].hand.len(), 1);
    assert_eq!(g3.players[0].hand[0].item.card(), cid("BG25_001"));

    // 4. Timewarped Sergeant permanently improves Deathrattle Health when gaining Attack.
    let mut sgt = minion(&mut g3, 0, "BG37_Giant_820");
    let sgt_eid = sgt.eid;
    sgt.set_stats(8, 5);
    let mut buddy = minion(&mut g3, 0, "BG25_001");
    buddy.set_stats(2, 2);
    g3.players[0].board = vec![sgt, buddy];
    g3.with_recruit(0, |c| {
        c.buff(sgt_eid, 2, 0); // Attack gain #1 -> counter becomes 1 (+6 Health DR)
        c.buff(sgt_eid, 2, 0); // Attack gain #2 -> counter becomes 2 (+9 Health DR)
        c.trigger_deathrattles(0, sgt_eid);
    });
    assert_eq!(g3.players[0].board[1].hp, 2 + 9);

    // 5. Timewarped Looter replaces Tier <= 2 shop minions with Bounties on Refresh.
    let mut g4 = game(28);
    g4.players[0].tier = 2; // all offered minions are Tier <= 2!
    g4.players[0].gold = 10;
    let looter = minion(&mut g4, 0, "BG37_Giant_233");
    g4.players[0].board = vec![looter];
    g4.apply(0, Action::Refresh).unwrap();
    assert!(
        g4.players[0]
            .shop
            .iter()
            .all(|s| s.item.as_minion().is_none()),
        "At Tier 2, Timewarped Looter must replace every offered minion with a Bounty"
    );
}

#[test]
fn scaled_sovereign_and_live_37_2_0_258741_sync() {
    // 1. Canonical 37.2.0.258741 IDs, golden links, and retired minions
    assert_eq!(db().len(), 4286);
    assert_eq!(db().golden_of(cid("BG37_011")), cid("BG37_011_G"));
    assert_eq!(db().golden_of(cid("BGFYM_009")), cid("BGFYM_009_G"));
    assert_eq!(db().get(cid("BG36_305")).name, "Growing Ooze");
    for retired in ["BG27_023", "BG34_171", "BG34_682"] {
        assert!(
            !db().get(cid(retired)).pools.minion,
            "{retired} is not in live 37.2.0.258741 minion pool"
        );
    }

    // 2. Scaled Sovereign (BG37_011): Activate (2) casts Dragonstorm; playing a Dragon refreshes Activate!
    let mut g = game(29);
    g.players[0].gold = 10;
    let sov = minion(&mut g, 0, "BG37_011"); // 5/7 Dragon
    g.players[0].board = vec![sov];
    assert!(g.can_activate(0, 0));
    g.apply(0, Action::Activate(0)).unwrap();
    assert_eq!(g.players[0].gold, 8);
    assert!(!g.can_activate(0, 0), "Used once this turn");
    // Play a Dragon from hand -> refreshes Scaled Sovereign's Activate!
    g.with_recruit(0, |c| {
        c.give_card(0, cid("BG37_009")); // Future Fighter (Dragon)
    });
    g.apply(0, Action::Play { hand: 0, pos: 1 }).unwrap();
    assert!(
        g.can_activate(0, 0),
        "Playing a Dragon must refresh Scaled Sovereign's Activate"
    );
    g.apply(0, Action::Activate(0)).unwrap();
    assert_eq!(g.players[0].gold, 6);
    // End of turn: Scaled Sovereign has 2 Dragonstorm buffs (+2/+2 each -> +4/+4 -> 9/11)
    let sov_eid = g.players[0].board[0].eid;
    g.with_recruit(0, |c| {
        c.run_minion_hook(0, sov_eid, |s| s.end_of_turn, 1, "end of turn");
    });
    assert_eq!(
        (g.players[0].board[0].atk, g.players[0].board[0].hp),
        (9, 11)
    );

    // Golden Scaled Sovereign (BG37_011_G): casts Dragonstorm twice in one Activate (+4/+4 at EOT)
    let mut g_gold = game(30);
    g_gold.players[0].gold = 10;
    let sov_g = minion(&mut g_gold, 0, "BG37_011_G"); // 10/14 Dragon
    let sov_g_eid = sov_g.eid;
    g_gold.players[0].board = vec![sov_g];
    g_gold.apply(0, Action::Activate(0)).unwrap();
    g_gold.with_recruit(0, |c| {
        c.run_minion_hook(0, sov_g_eid, |s| s.end_of_turn, 1, "end of turn");
    });
    assert_eq!(
        (
            g_gold.players[0].board[0].atk,
            g_gold.players[0].board[0].hp
        ),
        (14, 18)
    );

    // 3. Sanguine Champion (BG23_017) live 37.2.0.258741 value: +1/+1 Blood Gems
    let mut g2 = game(31);
    let sc = minion(&mut g2, 0, "BG23_017");
    let sc_eid = sc.eid;
    g2.players[0].board = vec![sc];
    g2.with_recruit(0, |c| {
        c.trigger_battlecry_ext(0, sc_eid);
    });
    assert_eq!(
        (g2.players[0].stats.gem_atk, g2.players[0].stats.gem_hp),
        (1, 1)
    );
}
