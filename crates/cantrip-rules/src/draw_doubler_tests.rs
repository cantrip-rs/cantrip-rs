//! Doublers of draws (#3449): K "if you would draw a card, draw two cards instead" effects make one draw 2^K, each its own
//! draw (CR 614.5, 121.2). Every draw that takes a card is made; from a library with no cards in it, once the player has
//! attempted to draw from it (CR 121.4, 704.5b), the draws left that only such effects would replace are more of the same
//! attempt and are not made (`replace::draws_only_repeat_an_attempt_from_an_empty_library`).

use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const ME: PlayerId = PlayerId(0);

fn you_would_draw(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(d) if d.player == asker.controller)
}

fn you_would_draw_from_nothing(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(d) if d.player == asker.controller && q.state().library_top(d.player).is_none())
}

fn instead(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Draw(d) = proposal {
        d.replaced = true;
    }
}

fn win(g: &mut dyn cantrip_api::Game, asker: &Asker, _: &Proposal, _: &Proposal) {
    g.win_game(asker.controller);
}

fn gain_one(g: &mut dyn cantrip_api::Game, asker: &Asker, _: &Proposal, _: &Proposal) {
    g.gain_life(asker.controller, 1);
}

static FILLER: CardDef = CardDef { name: "Filler", types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
/// "If you would draw a card, draw two cards instead." (Thought Reflection)
static DOUBLER: CardDef = CardDef {
    name: "Doubler",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Draw, you_would_draw, instead, "draws two cards instead").draws(2)],
    ..CardDef::BLANK
};
/// "If you would draw a card while your library has no cards in it, skip that draw instead." (Living Conundrum)
static SKIPPER: CardDef = CardDef {
    name: "Skipper",
    types: TypeSet::of(&[CardType::Creature]),
    replacements: &[replacement(ReplacementKind::Draw, you_would_draw_from_nothing, instead, "skips that draw instead")],
    ..CardDef::BLANK
};
/// "If you would draw a card while your library has no cards in it, you win the game instead." (Laboratory Maniac)
static WINNER: CardDef = CardDef {
    name: "Winner",
    types: TypeSet::of(&[CardType::Creature]),
    replacements: &[replacement(ReplacementKind::Draw, you_would_draw_from_nothing, instead, "wins the game instead").then(win)],
    ..CardDef::BLANK
};
/// "If you would draw a card, you gain 1 life instead."
static GAINER: CardDef = CardDef {
    name: "Gainer",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Draw, you_would_draw, instead, "gains 1 life instead").then(gain_one)],
    ..CardDef::BLANK
};

/// "If an opponent would draw a card, you draw a card instead": draws, but of another player's (Notion Thief's kind).
static THIEF: CardDef = CardDef {
    name: "Thief",
    types: TypeSet::of(&[CardType::Creature]),
    replacements: &[replacement(ReplacementKind::Draw, an_opponent_would_draw, instead, "draws a card instead").draws(1)],
    ..CardDef::BLANK
};

fn an_opponent_would_draw(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(d) if d.player != asker.controller)
}

static MAY_SKIP: Question = Question::new("SkipDraw", "skip that draw?", "", "Skip", "Draw");
/// "If you would draw a card, you may skip that draw instead": a skip, but the player's to take or not (CR 614.1a).
static MAY_SKIPPER: CardDef = CardDef {
    name: "May Skipper",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Draw, you_would_draw, instead, "may skip that draw instead").optional(&MAY_SKIP)],
    ..CardDef::BLANK
};

static DREDGE: Question = Question::new("Dredge", "dredge 1?", "", "Dredge", "Don't dredge");
/// "Dredge 1" (CR 702.52a-b): "as long as you have at least one card in your library, if you would draw a card, you may
/// instead mill a card" - from its owner's graveyard (the return to hand left out: the card stays to dredge again).
static DREDGER: CardDef = CardDef {
    name: "Dredger",
    types: TypeSet::of(&[CardType::Creature]),
    replacements: &[replacement(ReplacementKind::Draw, you_would_draw_with_a_card_to_mill, instead, "may mill a card instead (dredge 1)")
        .then(mill_one)
        .optional(&DREDGE)
        .in_graveyard()],
    ..CardDef::BLANK
};

fn you_would_draw_with_a_card_to_mill(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Draw(d) if d.player == asker.controller && q.state().library_cards(d.player).next().is_some())
}

fn mill_one(g: &mut dyn cantrip_api::Game, asker: &Asker, _: &Proposal, _: &Proposal) {
    g.mill(asker.controller, 1);
}

/// A game whose first player has `doublers` doublers on the battlefield and then each of `others`, seven Fillers in hand
/// and `library` in their library. Every question that orders the effects is answered with the first, which is a
/// doubler while one is left to apply (they come first, by source).
fn game(doublers: usize, others: &[&'static CardDef], library: usize) -> Game {
    game_with(doublers, others, library, &[], 0)
}

/// `game`, with a Dredger in the first player's graveyard.
fn game_dredging(doublers: usize, library: usize) -> Game {
    let mut game = game(doublers, &[], library);
    let id = game.state.push_obj(Obj::new(game.cards.id_of(&DREDGER), ME, Zone::graveyard(ME)));
    game.state.zone_push(Zone::graveyard(ME), id);
    game
}

/// `game`, the second player with each of `theirs` on the battlefield and `their_library` Fillers in their library.
fn game_with(doublers: usize, others: &[&'static CardDef], library: usize, theirs: &[&'static CardDef], their_library: usize) -> Game {
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([&FILLER, &DOUBLER, &SKIPPER, &WINNER, &GAINER, &THIEF, &MAY_SKIPPER, &DREDGER])));
    let deck: Vec<CardId> = std::iter::repeat_n(table.id_of(&FILLER), 7 + library).collect();
    let their_deck: Vec<CardId> = std::iter::repeat_n(table.id_of(&FILLER), their_library).collect();
    let mut game = Game::new(table, &Setup { decks: vec![deck, their_deck], ..Default::default() });
    let mine = std::iter::repeat_n(&DOUBLER, doublers).chain(others.iter().copied()).map(|def| (def, ME));
    for (def, controller) in mine.chain(theirs.iter().map(|&def| (def, PlayerId(1)))) {
        let id = game.state.push_obj(Obj::new(table.id_of(def), controller, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, id);
    }
    game.state.frame_push(Frame::new(FrameKind::Settle));
    let at = game.state.agenda.len() - 1;
    let answers = vec![Answer::Index(0); 2 << doublers.min(16)];
    game.state.update_frame(at, |f| f.answers = answers.into_iter().map(|a| (None, a)).collect());
    game
}

/// Has the first player draw one card: the cards they drew (the history's count, CR 121.1), and how many questions
/// ordering the effects were asked (CR 616.1) - one at each draw met by two or more, which is how many of the draws the
/// doublers make are made.
fn draw_one(game: &mut Game) -> (usize, usize) {
    let frame = game.state.agenda.len() - 1;
    let mut cx = Cx { g: game, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    crate::ops::draw_cards(&mut cx, ME, 1);
    assert!(cx.s().agenda[frame].pending.is_none(), "every question was answered");
    let asked = cx.cursor;
    (game.history().drawn(ME), asked)
}

/// CR 614.5, 121.2: eight doublers make one draw 256 draws, each its own: 256 cards drawn, every one recorded as drawn, and
/// each of the 127 draws met by more than one doubler asks their order.
#[test]
fn eight_doublers_draw_two_hundred_fifty_six_cards() {
    let mut g = game(8, &[], 300);
    assert_eq!(draw_one(&mut g), (256, 127));
    assert_eq!(g.state.zone(Zone::hand(ME)).len(), 7 + 256);
    assert!(!g.state.player(ME).drew_from_empty);
}

/// CR 121.4, 104.3c: 64 draws from a library of ten draw its ten cards and attempt the eleventh, and the player will lose
/// (CR 704.5b). The draws left after that attempt, which only the doublers would replace, attempt it again and are not
/// made: of the draws met by two or more doublers only those on the way to the eleven made are (1 + 1 + 1 + 2 + 3), not
/// all 31.
#[test]
fn draws_past_the_library_draw_its_cards_and_attempt_once() {
    let mut g = game(6, &[], 10);
    assert_eq!(draw_one(&mut g), (10, 8));
    assert_eq!(g.state.zone(Zone::hand(ME)).len(), 7 + 10);
    assert!(g.state.player(ME).drew_from_empty);
}

/// Thirty doublers (Extravagant Replication's copies of Thought Reflection) make one draw over a billion: from a library of
/// 250 they draw its 250 cards and attempt once more, each draw on the way made and the rest not.
#[test]
fn thirty_doublers_draw_the_library_and_attempt_once() {
    let mut g = game(30, &[], 250);
    assert_eq!(draw_one(&mut g), (250, 148));
    assert_eq!(g.state.zone(Zone::library(ME)).len(), 0);
    assert!(g.state.player(ME).drew_from_empty);
}

/// From an empty library, sixteen doublers apply once each on the way to the first attempt (fifteen questions), and the
/// 65,519 other draws they would make are not made.
#[test]
fn doublers_from_an_empty_library_attempt_once() {
    let mut g = game(16, &[], 0);
    assert_eq!(draw_one(&mut g), (0, 15));
    assert!(g.state.player(ME).drew_from_empty);
}

/// CR 121.6a, 614.6: an effect that skips a draw from an empty library applies to each draw the doublers make of it until
/// it has replaced it, so no draw is ever attempted, and the player doesn't lose; the draws left change nothing.
#[test]
fn a_skip_of_each_draw_from_an_empty_library_leaves_no_attempt() {
    let mut g = game(16, &[&SKIPPER], 0);
    assert_eq!(draw_one(&mut g), (0, 16));
    assert!(!g.state.player(ME).drew_from_empty);
}

/// CR 614.11, 104.1: "you win the game instead" of the first draw from an empty library wins it, and the draws the doublers
/// would make after it, in a game that has ended, are not made.
#[test]
fn a_win_instead_of_the_first_draw_from_an_empty_library_ends_the_draws() {
    let mut g = game(16, &[&WINNER], 0);
    assert_eq!(draw_one(&mut g), (0, 16));
    assert!(g.state.is_over());
    assert!(!g.state.player(ME).lost);
}

/// An effect that does more than draw (gaining life instead) sees each of the draws from an empty library: three doublers
/// first, then it, gain 8 life.
#[test]
fn an_effect_that_does_more_than_draw_sees_every_draw_from_an_empty_library() {
    let mut g = game(3, &[&GAINER], 0);
    assert_eq!(draw_one(&mut g), (0, 7));
    assert_eq!(g.state.player(ME).life, 20 + 8);
}

/// CR 614.5, 616.1: an opponent's effect that has them draw instead of the player (Notion Thief's kind) makes draws, but
/// not the player's own: after an attempt from the empty library this resolution, each of the eight draws three doublers
/// make of one still meets it, and the opponent draws eight.
#[test]
fn an_opponents_draw_instead_sees_every_draw_after_an_attempt() {
    let mut g = game_with(3, &[], 0, &[&THIEF], 20);
    g.state.update_player(ME, |p| p.drew_from_empty = true);
    assert_eq!(draw_one(&mut g), (0, 7));
    assert_eq!(g.history().drawn(PlayerId(1)), 8);
}

/// CR 614.1a: a skip the player may take or not is theirs at each draw: with three doublers from an empty library, each
/// of the eight draws they make is put to it (one question each), as are the orders of the seven met by more than one.
#[test]
fn a_skip_the_player_may_decline_is_asked_at_every_draw() {
    let mut g = game(3, &[&MAY_SKIPPER], 0);
    assert_eq!(draw_one(&mut g), (0, 7 + 8));
    assert!(!g.state.player(ME).drew_from_empty);
}

/// CR 702.52b: dredge needs cards in the library to mill, so a dredge card in the graveyard replaces no draw from an empty
/// one: sixteen doublers still apply once each on the way to the first attempt (fifteen questions), not 65,535 times.
#[test]
fn a_dredge_card_in_the_graveyard_does_not_keep_the_draws_from_an_empty_library() {
    let mut g = game_dredging(16, 0);
    assert_eq!(draw_one(&mut g), (0, 15));
    assert!(g.state.player(ME).drew_from_empty);
}

/// CR 702.52a, 614.1a: with cards in the library, dredge is offered at each draw: three doublers make one draw eight, each
/// dredged (taken) in place of drawing - eight cards milled, none drawn, seven ordering questions and eight dredges asked.
#[test]
fn dredge_is_offered_at_every_draw_while_the_library_has_cards() {
    let mut g = game_dredging(3, 20);
    assert_eq!(draw_one(&mut g), (0, 7 + 8));
    assert_eq!(g.state.zone(Zone::library(ME)).len(), 20 - 8);
    assert_eq!(g.state.zone(Zone::graveyard(ME)).len(), 1 + 8);
}
