//! Coin flips under static abilities, over test cards. With Edgar, King of Figaro's rule, which states the result (CR 705.3): it
//! is asked once of a set of coins flipped together, and a coin flip for heads it fixes is won as well. With Krark's Thumb's,
//! each coin is flipped twice and one flip ignored (CR 614.1a, 705.1).

use crate::{Cx, Frame, FrameKind, Game, Setup};
use cantrip_api::*;

/// "The first time you flip one or more coins each turn, those coins come up heads and you win those flips."
fn first_flips_each_turn(q: &dyn Query, me: &Asker, player: PlayerId) -> bool {
    player == me.controller
        && !q.history().this_turn().iter().any(|r| matches!(r.event, Event::CoinFlipped { player: p, .. } if p == player))
}

static COIN: CardDef = CardDef { name: "Coin Test Relic", types: TypeSet::of(&[CardType::Artifact]), coin_flip_rules: &[first_flips_each_turn], ..CardDef::BLANK };

/// "If you would flip a coin, instead flip two coins and ignore one."
fn yours(_: &dyn Query, me: &Asker, player: PlayerId) -> bool {
    player == me.controller
}

static THUMB: CardDef = CardDef { name: "Thumb Test Relic", types: TypeSet::of(&[CardType::Artifact]), coin_doublers: &[yours], ..CardDef::BLANK };

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// `game_with` the Coin Test Relic alone, every die forced to show 2 (a lost flip, or tails).
fn game() -> Game {
    game_with(&[&COIN], &[2; 10], Vec::new())
}

/// A game with `relics` on `YOU`'s battlefield, the next dice forced to show `dice`, and a frame to settle in that has `answers`
/// to its questions.
fn game_with(relics: &[&'static CardDef], dice: &[u8], answers: Vec<Answer>) -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&COIN, &THUMB])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    for relic in relics {
        let id = game.state.push_obj(Obj::new(table.id_of(relic), YOU, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
    }
    game.state.see_statics();
    game.state.force_rolls(dice);
    let mut frame = Frame::new(FrameKind::Settle);
    frame.answers = answers.into_iter().map(|answer| (Some(YOU), answer)).collect();
    game.state.frame_push(frame);
    game
}

fn flips(cx: &Cx, player: PlayerId) -> Vec<CoinFlip> {
    cx.history()
        .this_turn()
        .iter()
        .filter_map(|r| match r.event {
            Event::CoinFlipped { player: p, result } if p == player => Some(result),
            _ => None,
        })
        .collect()
}

/// Three coins flipped together are one set: the rule, asked once before any is flipped, makes every one heads and won.
/// The next flip that turn is the second time, and comes up as the die says.
#[test]
fn coins_flipped_together_are_all_fixed_and_a_later_flip_is_not() {
    let mut game = game();
    let frame = game.state.agenda.len() - 1;
    let mut cx = Cx { g: &mut game, frame, cursor: 0, mana_source: None, entering: None, damage: None, lineage: Vec::new(), asked_at: None, doer: None, producing: None, reached: None };
    assert_eq!(cantrip_api::Game::flip_coins_for_heads(&mut cx, YOU, 3), vec![true, true, true]);
    assert_eq!(flips(&cx, YOU), vec![CoinFlip::WonHeads; 3]);
    assert!(!cantrip_api::Game::flip_coin(&mut cx, YOU));
    assert_eq!(flips(&cx, YOU).last(), Some(&CoinFlip::Lost));
}

/// CR 705.3: a flip for heads the rule fixes is won as well as heads - `won()` is what "whenever you win a coin flip" reads.
/// The rule's controller's opponent flips as the die says.
#[test]
fn a_fixed_flip_for_heads_is_won_and_an_opponents_flip_is_not_fixed() {
    let mut game = game();
    let frame = game.state.agenda.len() - 1;
    let mut cx = Cx { g: &mut game, frame, cursor: 0, mana_source: None, entering: None, damage: None, lineage: Vec::new(), asked_at: None, doer: None, producing: None, reached: None };
    assert!(cantrip_api::Game::flip_coin_for_heads(&mut cx, YOU));
    let mine = flips(&cx, YOU);
    assert_eq!(mine, vec![CoinFlip::WonHeads]);
    assert!(mine[0].won() && mine[0].heads());
    assert!(!cantrip_api::Game::flip_coin_for_heads(&mut cx, THEM));
    assert_eq!(flips(&cx, THEM), vec![CoinFlip::Tails]);
}

fn cx(game: &mut Game) -> Cx<'_> {
    let frame = game.state.agenda.len() - 1;
    Cx { g: game, frame, cursor: 0, mana_source: None, entering: None, damage: None, lineage: Vec::new(), asked_at: None, doer: None, producing: None, reached: None }
}

/// What a run of flips is asked, if anything.
fn asked(game: &Game) -> Option<Vec<Label>> {
    match &game.state.agenda.last().unwrap().pending.as_ref()?.kind {
        RequestKind::ChooseModes { modes, .. } => Some(modes.clone()),
        other => panic!("not a coin's results: {other:?}"),
    }
}

/// Two flips of one coin that came up the same ask nothing, and only one of them happened: one event. The opponent's coin is
/// flipped once.
#[test]
fn a_doubled_flip_that_came_up_the_same_twice_is_one_flip() {
    let mut game = game_with(&[&THUMB], &[1, 1, 2, 2, 2, 1], Vec::new());
    let mut cx = cx(&mut game);
    assert!(cantrip_api::Game::flip_coin(&mut cx, YOU));
    assert!(!cantrip_api::Game::flip_coin(&mut cx, YOU));
    assert_eq!(flips(&cx, YOU), vec![CoinFlip::Won, CoinFlip::Lost]);
    assert!(!cantrip_api::Game::flip_coin(&mut cx, THEM));
    assert!(cantrip_api::Game::flip_coin(&mut cx, THEM));
    assert_eq!(asked(cx.g), None);
}

/// Every coin of a set is flipped twice before the first choice, which shows what each of them came to (the ruling of
/// 2019-01-25): the second of three came up the same twice, the first and the third both ways.
#[test]
fn every_coin_of_a_set_is_seen_before_one_is_ignored() {
    let dice = [1, 2, 2, 2, 2, 1];
    let mut first = game_with(&[&THUMB], &dice, Vec::new());
    cantrip_api::Game::flip_coins(&mut cx(&mut first), YOU, 3);
    let shown = |coin, called, set: [Option<bool>; 3]| Label::CoinFlip { called, coin, set: set.to_vec() };
    assert_eq!(asked(&first), Some(vec![shown(0, true, [Some(true), Some(false), None]), shown(0, true, [Some(false), Some(false), None])]));

    let mut second = game_with(&[&THUMB], &dice, vec![Answer::Modes(vec![1])]);
    cantrip_api::Game::flip_coins_for_heads(&mut cx(&mut second), YOU, 3);
    assert_eq!(asked(&second), Some(vec![shown(2, false, [Some(false), Some(false), Some(true)]), shown(2, false, [Some(false), Some(false), Some(false)])]));

    let mut done = game_with(&[&THUMB], &dice, vec![Answer::Modes(vec![1]), Answer::Modes(vec![0])]);
    let mut cx = cx(&mut done);
    assert_eq!(cantrip_api::Game::flip_coins(&mut cx, YOU, 3), vec![false, false, true]);
    assert_eq!(flips(&cx, YOU), vec![CoinFlip::Lost, CoinFlip::Lost, CoinFlip::Won]);
    assert_eq!(asked(cx.g), None);
}

/// Two such abilities apply one after the other (CR 616.1f): four flips of one coin, three of them ignored.
#[test]
fn two_doublers_flip_a_coin_four_times() {
    let mut game = game_with(&[&THUMB, &THUMB], &[2, 2, 2, 1, 2, 2, 2, 2], vec![Answer::Modes(vec![0])]);
    let mut cx = cx(&mut game);
    assert!(cantrip_api::Game::flip_coin(&mut cx, YOU));
    assert!(!cantrip_api::Game::flip_coin(&mut cx, YOU));
    assert_eq!(flips(&cx, YOU), vec![CoinFlip::Won, CoinFlip::Lost]);
}

/// A result an effect states (CR 705.3) is every flip's, so there is nothing to choose between.
#[test]
fn a_doubled_flip_with_a_fixed_result_asks_nothing() {
    let mut game = game_with(&[&THUMB, &COIN], &[1, 2, 2, 2], Vec::new());
    let mut cx = cx(&mut game);
    assert_eq!(cantrip_api::Game::flip_coins(&mut cx, YOU, 2), vec![true, true]);
    assert_eq!(flips(&cx, YOU), vec![CoinFlip::WonHeads; 2]);
    assert_eq!(asked(cx.g), None);
}
