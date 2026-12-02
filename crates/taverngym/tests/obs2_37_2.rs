//! Observation v2 (Patch 37.2 build): dimensions, v1 prefix, extension blocks, batch parity,
//! and the player-view contract.

use taverngym::actions::{Action, N_ACTIONS};
use taverngym::batch::BatchEnv;
use taverngym::cards::cid;
use taverngym::obs::{OBS_CARDS, OBS_FLOATS, observe};
use taverngym::obs2::{
    CARD_BLOCKS, FLOAT_BLOCKS, G37_2_F, OBS2_CARDS, OBS2_FLOATS, X_MISSION, observe2,
};
use taverngym::{Game, RulesConfig};

fn started(seed: u64) -> Game {
    let mut g = Game::new(seed, RulesConfig::default());
    for p in 0..8 {
        g.apply(p, Action::Choose(0)).unwrap();
    }
    g
}

fn block(name: &str) -> (usize, usize) {
    let mut off = OBS_FLOATS;
    for (n, k) in FLOAT_BLOCKS {
        if n == name {
            return (off, k);
        }
        off += k;
    }
    panic!("no block {name}");
}

#[test]
fn dimensions() {
    assert_eq!(OBS_FLOATS, 3317);
    assert_eq!(OBS_CARDS, 124);
    assert_eq!(OBS2_CARDS, 447);
    assert_eq!(OBS2_FLOATS, 4137);
    assert_eq!(FLOAT_BLOCKS.len(), 19);
    assert_eq!(CARD_BLOCKS.len(), 13);
    assert_eq!(block("g37_2").1, G37_2_F);
    let g = started(1);
    let o = observe2(&g, 0);
    assert_eq!(o.floats.len(), OBS2_FLOATS);
    assert_eq!(o.cards.len(), OBS2_CARDS);
}

#[test]
fn v1_prefix_is_identical() {
    let g = started(7);
    for p in 0..8 {
        let a = observe(&g, p);
        let b = observe2(&g, p);
        assert_eq!(a.floats[..], b.floats[..OBS_FLOATS]);
        assert_eq!(a.cards[..], b.cards[..OBS_CARDS]);
    }
}

#[test]
fn extension_blocks_reflect_state() {
    let mut g = started(11);
    g.turn = 4;
    {
        let pl = &mut g.players[0];
        pl.stats.beast_atk = 5;
        pl.stats.ooze_hp = 3;
        pl.stats.minions_bought_turn = 2;
        pl.chronum_balance = 3;
    }
    let (m, _) = block("board_mission");
    let (s, _) = block("g37_2");
    let o = observe2(&g, 0);
    // no minion on board yet: mission block is zero
    assert!(o.floats[m..m + 7 * X_MISSION].iter().all(|x| *x == 0.0));
    let f = &o.floats[s..s + G37_2_F];
    assert_eq!(f[0], 1.0, "timewarp enabled by default");
    assert_eq!(f[4], 3.0, "chronum balance");
    assert_eq!(f[5], 2.0, "minions bought this turn");
    assert_eq!(f[7], 3.0, "ooze hp");
    assert_eq!(f[8], 5.0, "beast atk");
    assert_eq!(f[15], g.cfg.deity_threshold as f32);
    // minor timewarp is on turn 6: from turn 4 it is 3 turns away (counted inclusive)
    assert_eq!(f[1], (g.cfg.timewarp_turns[0] - g.turn + 1) as f32);
}

#[test]
fn mission_block_reads_minion() {
    let mut g = started(13);
    let mut m = g.with_recruit(0, |c| c.new_minion(0, cid("BG28_590")));
    m.mission_progress = 2;
    m.mission_done = true;
    g.players[0].board.push(m);
    let (b, _) = block("board_mission");
    let o = observe2(&g, 0);
    assert_eq!(o.floats[b], 2.0);
    assert_eq!(o.floats[b + 1], 1.0);
    assert!(o.floats[b + 2..b + 14].iter().all(|x| *x == 0.0));
}

#[test]
fn batch_matches_game() {
    let env = BatchEnv::new(2, 5, RulesConfig::default(), vec![0, 3], 2).unwrap();
    let n = env.n_slots();
    let mut f = vec![0f32; n * OBS2_FLOATS];
    let mut c = vec![0i32; n * OBS2_CARDS];
    let mut m = vec![0u8; n * N_ACTIONS];
    let mut r = vec![0u8; n];
    env.observe2(&mut f, &mut c, &mut m, &mut r).unwrap();
    for slot in 0..n {
        let (gi, seat) = (slot / 2, env.controlled()[slot % 2]);
        let o = observe2(env.game(gi), seat);
        assert_eq!(
            f[slot * OBS2_FLOATS..(slot + 1) * OBS2_FLOATS],
            o.floats[..]
        );
        assert_eq!(c[slot * OBS2_CARDS..(slot + 1) * OBS2_CARDS], o.cards[..]);
    }
    assert!(env.observe2(&mut f[1..], &mut c, &mut m, &mut r).is_err());
}

#[test]
fn player_view_hides_internals() {
    let g = started(3);
    let v = taverngym::visible::player_view(&g, 0).to_string();
    for key in ["\"eid\"", "\"hid\"", "\"sid\"", "\"seed\""] {
        assert!(!v.contains(key), "{key} leaked");
    }
    assert!(v.contains("timewarp_timing"));
}
