//! 37.2 cards: a sample of the new and returning shop cards, the spells and tokens they give,
//! and the Timewarped cards, each checked through the engine paths they use.

mod common;
use common::*;
use taverngym::state::ShopSlot;

/// Deserted Golem: a vanilla 5/5 token without a script.
const GOLEM: &str = "BG29_864t";
const ALLEYCAT: &str = "BG_CFM_315";

fn eid(g: &Game, p: PlayerId, i: usize) -> u32 {
    g.players[p].board[i].eid
}

/// Activate the minion at `idx`; answer a target choice with the board minion at `target`.
fn activate(g: &mut Game, p: PlayerId, idx: usize, target: Option<u32>) {
    g.players[p].gold = 10;
    g.apply(p, Action::Activate(idx)).unwrap();
    if let Some(t) = target {
        let Some(Pending::Target { options, .. }) = g.players[p].pending.last() else {
            panic!("expected a target choice")
        };
        let i = options.iter().position(|e| *e == t).unwrap();
        g.apply(p, Action::Choose(i)).unwrap();
    }
}

fn put_in_shop(g: &mut Game, p: PlayerId, id: &str) -> usize {
    let m = minion(g, p, id);
    let sid = g.alloc_eid();
    g.players[p].shop.push(ShopSlot::new(sid, Item::Minion(m)));
    g.players[p].shop.len() - 1
}

#[test]
fn echoing_roar_attaches_an_end_of_turn_buff() {
    let mut g = game(1);
    set_board(&mut g, 0, &[GOLEM]);
    give(&mut g, 0, "BG28_814");
    cast_on(&mut g, 0, 0);
    assert_eq!(stats(&g, 0), [(5, 5)]);
    assert!(g.players[0].board[0].attached.contains(&cid("BG28_814")));
    g.apply(0, Action::EndTurn).unwrap();
    assert_eq!(stats(&g, 0), [(8, 8)]);
}

#[test]
fn command_the_elements_gives_the_four_invocations() {
    let mut g = game(2);
    give(&mut g, 0, "BG37_894");
    play_last(&mut g, 0);
    let hand: Vec<CardId> = g.players[0].hand.iter().map(|h| h.item.card()).collect();
    for id in ["BG37_891", "BG37_892", "BG37_893", "BG37_890"] {
        assert!(hand.contains(&cid(id)), "{id} missing");
    }
}

#[test]
fn an_invocation_gives_its_keyword_only_to_an_elemental() {
    let mut g = game(3);
    // Sellemental (an Elemental) and a Golem.
    set_board(&mut g, 0, &["BGS_115", GOLEM]);
    give(&mut g, 0, "BG37_891");
    cast_on(&mut g, 0, 0);
    give(&mut g, 0, "BG37_891");
    cast_on(&mut g, 0, 1);
    assert!(g.players[0].board[0].has(Kw::TAUNT));
    assert!(!g.players[0].board[1].has(Kw::TAUNT));
    assert_eq!(stats(&g, 0)[1], (8, 8));
}

#[test]
fn goldrinns_blessing_gives_beasts_stats_for_the_game() {
    let mut g = game(4);
    set_board(&mut g, 0, &[ALLEYCAT, GOLEM]);
    give(&mut g, 0, "BG37_320");
    play_last(&mut g, 0);
    assert_eq!(g.players[0].stats.beast_atk, 2);
    assert_eq!(stats(&g, 0), [(3, 3), (5, 5)]);
}

#[test]
fn power_of_snake_eyes_makes_lucky_roll_the_second_hero_power() {
    let mut g = game(5);
    give(&mut g, 0, "BG37_HeroPowerSpell_000");
    play_last(&mut g, 0);
    assert_eq!(g.players[0].powers.len(), 2);
    assert_eq!(db().get(g.players[0].powers[1].card).name, "Lucky Roll");
}

#[test]
fn cut_rate_crewman_costs_two() {
    let mut g = game(6);
    let i = put_in_shop(&mut g, 0, "BG37_238");
    assert_eq!(g.slot_price(0, i).unwrap().0, 2);
    let j = put_in_shop(&mut g, 0, GOLEM);
    assert_eq!(g.slot_price(0, j).unwrap().0, g.cfg.buy_cost);
}

#[test]
fn ancestral_automaton_counts_the_others_summoned() {
    let mut g = game(7);
    for _ in 0..3 {
        give(&mut g, 0, "BG_TTN_401");
        play_last(&mut g, 0);
    }
    assert_eq!(g.players[0].stats.automatons_summoned, 3);
    let base = db().get(cid("BG_TTN_401"));
    // The last one has two others; the first one too.
    for m in &g.players[0].board {
        assert_eq!((m.atk, m.hp), (base.atk + 8, base.hp + 4));
    }
}

#[test]
fn timewarped_duke_grows_with_discarded_cards() {
    let mut g = game(8);
    set_board(&mut g, 0, &["BG37_Giant_523"]);
    let base = (g.players[0].board[0].atk, g.players[0].board[0].hp);
    let h = give(&mut g, 0, GOLEM);
    g.with_recruit(0, |c| {
        taverngym::recruit::discard_card(c, 0, h);
    });
    assert_eq!(stats(&g, 0), [(base.0 + 3, base.1 + 3)]);
}

#[test]
fn timewarped_tumor_absorbs_a_discarded_minion() {
    let mut g = game(9);
    set_board(&mut g, 0, &["BG37_Giant_525"]);
    let before = stats(&g, 0)[0];
    let h = give(&mut g, 0, GOLEM);
    g.with_recruit(0, |c| {
        taverngym::recruit::discard_card(c, 0, h);
    });
    assert_eq!(stats(&g, 0), [(before.0 + 5, before.1 + 5)]);
}

#[test]
fn timewarped_hardlight_gains_the_damage_a_shield_prevents() {
    let mut g = game(10);
    set_board(&mut g, 0, &["BG37_176", GOLEM]);
    g.players[0].board[1].kw.set(Kw::DIVINE_SHIELD);
    g.players[0].board[1].shield_hits = 1;
    let before = g.players[0].board[0].atk;
    let (hl, golem) = (eid(&g, 0, 0), eid(&g, 0, 1));
    let mut c = combat_ctx(&mut g);
    c.damage(0, golem, 4);
    assert_eq!(c.minion(hl).unwrap().atk, before + 4);
    assert!(!c.minion(golem).unwrap().has(Kw::DIVINE_SHIELD));
}

#[test]
fn timewarped_clan_trainer_doubles_the_two_lowest_attack_minions() {
    let mut g = game(11);
    set_board(&mut g, 0, &["BG37_Giant_891", GOLEM, ALLEYCAT]);
    g.players[0].board[0].atk = 9;
    activate(&mut g, 0, 0, None);
    assert_eq!(stats(&g, 0)[1..], [(10, 10), (2, 2)]);
}

#[test]
fn timewarped_kthir_discards_the_hand_for_stats() {
    let mut g = game(12);
    set_board(&mut g, 0, &["BG37_Giant_526", GOLEM]);
    give(&mut g, 0, GOLEM);
    give(&mut g, 0, ALLEYCAT);
    activate(&mut g, 0, 0, None);
    assert!(g.players[0].hand.is_empty());
    assert_eq!(stats(&g, 0)[1], (11, 11));
}

#[test]
fn timewarped_nether_construct_doubles_tavern_minions() {
    let mut g = game(13);
    set_board(&mut g, 0, &["BG37_Giant_831"]);
    g.players[0].shop.clear();
    put_in_shop(&mut g, 0, GOLEM);
    activate(&mut g, 0, 0, None);
    let m = g.players[0].shop[0].item.as_minion().unwrap();
    assert_eq!((m.atk, m.hp), (10, 10));
}

#[test]
fn squirky_makes_a_stat_spell_give_more() {
    let mut g = game(14);
    set_board(&mut g, 0, &["BG37_862", GOLEM]);
    let h = give(&mut g, 0, "BG28_814");
    g.players[0].gold = 10;
    g.apply(0, Action::Activate(0)).unwrap();
    let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
        panic!("expected a hand choice")
    };
    let i = options.iter().position(|e| *e == h).unwrap();
    g.apply(0, Action::Choose(i)).unwrap();
    // The tagged copy gives +3/+3 more when it buffs (`Ctx::spell_buff`).
    let Item::Spell { data, .. } = g.players[0].hand[0].item else {
        panic!("a spell")
    };
    assert_eq!(taverngym::content::new372_d::squirky_extra(data), 3);
}

#[test]
fn timewarped_concierge_discounts_stat_spells() {
    let mut g = game(15);
    let roar = cid("BG28_814");
    let cost = db().get(roar).cost;
    assert_eq!(g.spell_price(0, roar), cost);
    set_board(&mut g, 0, &["BG37_Giant_231"]);
    assert_eq!(g.spell_price(0, roar), (cost - 1).max(0));
}

#[test]
fn every_pool_card_has_a_script() {
    let missing: Vec<String> = db()
        .iter()
        .filter(|d| d.normal.is_none())
        .filter(|d| d.pools.minion || d.pools.spell || d.pools.timewarp || d.pools.tier7)
        .filter(|d| !taverngym::script::implemented(d.cid))
        .map(|d| format!("{} {}", d.id, d.name))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

/// Cast `id` from the hand with a Tavern-spell bonus of +3/+1 that is gone again afterwards.
fn cast_with_bonus(g: &mut Game, id: &str) {
    (g.players[0].stats.spell_atk, g.players[0].stats.spell_hp) = (3, 1);
    give(g, 0, id);
    if id == "BG28_814" {
        cast_on(g, 0, 0);
    } else {
        play_last(g, 0);
    }
    (g.players[0].stats.spell_atk, g.players[0].stats.spell_hp) = (0, 0);
}

#[test]
fn end_of_turn_spells_keep_the_bonus_they_were_cast_with() {
    // Echoing Roar +3/+3 and Dragonstorm +2/+2, on a Dragon.
    for (id, n) in [("BG28_814", 3), ("BG37_311", 2)] {
        let mut g = game(20);
        set_board(&mut g, 0, &["BG35_814"]);
        let (a, h) = stats(&g, 0)[0];
        cast_with_bonus(&mut g, id);
        assert_eq!(stats(&g, 0), [(a, h)], "{id}: nothing yet");
        // A second copy without a bonus keeps its own number.
        give(&mut g, 0, id);
        if id == "BG28_814" {
            cast_on(&mut g, 0, 0);
        } else {
            play_last(&mut g, 0);
        }
        g.apply(0, Action::EndTurn).unwrap();
        assert_eq!(stats(&g, 0)[0], (a + 2 * n + 3, h + 2 * n + 1), "{id}");
    }
}

#[test]
fn goldrinns_blessing_takes_the_tavern_spell_bonus() {
    let mut g = game(21);
    set_board(&mut g, 0, &[ALLEYCAT, GOLEM]);
    cast_with_bonus(&mut g, "BG37_320");
    assert_eq!(stats(&g, 0), [(1 + 5, 1 + 3), (5, 5)]);
}

#[test]
fn squirky_improves_spells_that_give_stats_later() {
    for (id, n) in [("BG28_814", 3), ("BG37_320", 2)] {
        let mut g = game(22);
        set_board(&mut g, 0, &[ALLEYCAT, "BG37_862"]);
        let h = give(&mut g, 0, id);
        activate(&mut g, 0, 1, Some(h));
        if id == "BG28_814" {
            cast_on(&mut g, 0, 0);
            g.apply(0, Action::EndTurn).unwrap();
        } else {
            play_last(&mut g, 0);
        }
        assert_eq!(stats(&g, 0)[0], (1 + n + 3, 1 + n + 3), "{id}");
    }
}

#[test]
fn engineers_trigger_as_often_as_your_end_of_turn_effects() {
    // Echoing Roar on a Golem: +3/+3 per trigger. Efficient Engineer picks it, Timewarped
    // Engineer triggers everything.
    for (engineer, pick) in [("BG31_301", true), ("BG37_Giant_401", false)] {
        for (drakkari, times) in [(false, 1), (true, 2)] {
            let mut g = game(23);
            let board = [GOLEM, engineer, "BG26_ICC_901"];
            set_board(&mut g, 0, &board[..if drakkari { 3 } else { 2 }]);
            give(&mut g, 0, "BG28_814");
            cast_on(&mut g, 0, 0);
            let target = pick.then(|| eid(&g, 0, 0));
            activate(&mut g, 0, 1, target);
            let gain = 5 + 3 * times;
            assert_eq!(stats(&g, 0)[0], (gain, gain), "{engineer} {drakkari}");
        }
    }
}

#[test]
fn a_timewarp_offer_does_not_always_hold_two_cards_of_the_main_type() {
    use taverngym::content::timewarp;
    let mut seen = [0; 4];
    for seed in 0..60 {
        let mut g = game(900 + seed);
        g.lobby_races = g.lobby_races.union(Races::MURLOC);
        set_board(&mut g, 0, &["BG22_202"; 3]);
        let offer = g.with_recruit(0, |c| timewarp::offer(c, 0, true));
        let tied = |o: &(Item, i32)| {
            o.0.as_minion().is_some() && db().get(o.0.card()).tw_types.intersects(Races::MURLOC)
        };
        seen[offer.iter().filter(|o| tied(o)).count()] += 1;
    }
    assert_eq!(seen[0], 0, "always at least one: {seen:?}");
    assert!(
        seen[1] > 0 && seen[2] + seen[3] > 0,
        "one or more: {seen:?}"
    );
}

#[test]
fn the_observation_shows_squirkys_extra_and_not_its_tag() {
    use taverngym::content::new372_d::shown_spell_data;
    let mut g = game(24);
    set_board(&mut g, 0, &[ALLEYCAT, "BG37_862"]);
    let h = give(&mut g, 0, "BG28_814");
    activate(&mut g, 0, 1, Some(h));
    let Item::Spell { data, .. } = g.players[0].hand[0].item else {
        panic!("a spell")
    };
    assert_eq!(shown_spell_data(data), 3);
    assert_eq!(shown_spell_data(5), 5, "other data is unchanged");
}
