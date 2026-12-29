//! What an "instead" effect does in place of an event (CR 614.1a, 614.6), for three kinds of it: a player losing the game
//! (`replace::would_lose`: Stunning Reversal's "the next time you would lose the game this turn, instead ..."), met by every loss
//! but a concession and done once the event the loss was a part of is over; a token creation its controller has a choice of ways to
//! change (`ReplacementDef::alternatives`: Jinnie Fay's "you may instead create ... or ..."), asked once for each event; and whose
//! control a token is created under (CR 616.1b, `replace::next_whose_control`: Crafty Cutpurse), which comes before every other
//! replacement of the creation. Over test cards.

use crate::replace::{NewToken, token_batch};
use crate::{Cx, Game, Setup, ops, settle};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const P1: PlayerId = PlayerId(0);
const P2: PlayerId = PlayerId(1);
const P3: PlayerId = PlayerId(2);

fn you_would_lose(_: &dyn Query, asker: &Asker, _: ObjectId, p: &Proposal) -> bool {
    matches!(p, Proposal::GameLoss(l) if l.player == asker.controller)
}
fn not_lost(_: &dyn Query, _: &Asker, _: ObjectId, p: &mut Proposal) {
    if let Proposal::GameLoss(l) = p {
        l.replaced = true;
    }
}
fn life_becomes_one(g: &mut dyn cantrip_api::Game, asker: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
    g.set_life_total(asker.controller, 1);
    Vec::new()
}

fn an_opponent_would_create(_: &dyn Query, asker: &Asker, _: ObjectId, p: &Proposal) -> bool {
    matches!(p, Proposal::TokenCreation(t) if t.controller != asker.controller)
}
fn you_create(_: &dyn Query, asker: &Asker, _: ObjectId, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        t.controller = asker.controller;
    }
}

static STONE: CardDef = CardDef { name: "Instead Stone", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };
/// "The next time you would lose the game this turn, instead your life total becomes 1."
static REVERSAL: CardDef = CardDef {
    name: "Instead Reversal",
    granted_replacements: &[granted_replacement(ReplacementKind::GameLoss, you_would_lose, not_lost, "life becomes 1").once().then(life_becomes_one)],
    ..STONE
};
/// "Each token that would be created under an opponent's control this turn is created under your control instead."
static CUTPURSE: CardDef = CardDef {
    name: "Instead Cutpurse",
    granted_replacements: &[granted_replacement(ReplacementKind::TokenCreation, an_opponent_would_create, you_create, "yours").of_whose_control()],
    ..STONE
};
/// "You can't lose the game."
static ANGEL: CardDef = CardDef { name: "Instead Angel", loss_rules: &[cantrip_mechanics::statics::you_cant_lose_the_game], ..STONE };

static CLUE: CardDef = CardDef { types: TypeSet::of(&[CardType::Artifact]), ..cantrip_api::token!(Clue) };
static FOOD: CardDef = CardDef { types: TypeSet::of(&[CardType::Artifact]), ..cantrip_api::token!(Food) };
static TREASURE: CardDef = CardDef { types: TypeSet::of(&[CardType::Artifact]), ..cantrip_api::token!(Treasure) };

fn yours(_: &dyn Query, me: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::TokenCreation(t) if t.controller == me.controller)
}
fn you_would_create(_: &dyn Query, me: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::TokenCreation(t) if t.creator == me.controller)
}
fn foods(q: &dyn Query, me: &Asker, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        cantrip_mechanics::replacements::become_tokens(q, me, t, &FOOD);
    }
}
fn treasures(q: &dyn Query, me: &Asker, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        cantrip_mechanics::replacements::become_tokens(q, me, t, &TREASURE);
    }
}
fn twice(_: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        t.count *= 2;
    }
}
/// "If you would create one or more tokens, instead create that many Foods or that many Treasures."
static EITHER: CardDef = CardDef {
    name: "Instead Either",
    replacements: &[tokens_replaced_by_one_of(you_would_create, &[foods, treasures], "Foods or Treasures")],
    labels: &["that many Foods", "that many Treasures"],
    ..STONE
};
/// "If one or more tokens would be created under your control, twice that many of those tokens are created instead."
static DOUBLER: CardDef =
    CardDef { name: "Instead Doubler", replacements: &[replacement(ReplacementKind::TokenCreation, yours, twice, "twice that many")], ..STONE };

fn game(players: usize) -> Game {
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new([&STONE, &REVERSAL, &CUTPURSE, &ANGEL, &CLUE, &FOOD, &TREASURE, &EITHER, &DOUBLER])));
    let mut g = Game::new(table, &Setup { decks: vec![vec![table.id_of(&STONE); 20]; players], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.number = 5;
        t.active = P1;
        t.priority = P1;
        t.set_step(Step::PrecombatMain);
        t.began = true;
    });
    g.state.frame_push(Frame::new(FrameKind::Settle));
    g
}

/// The run answers its questions with `answers`, in turn.
fn answering(g: &mut Game, answers: &[(PlayerId, Answer)]) {
    let at = g.state.agenda.len() - 1;
    g.state.update_frame(at, |f| f.answers = answers.iter().map(|(p, a)| (Some(*p), a.clone())).collect());
}

fn cx(g: &mut Game) -> Cx<'_> {
    let frame = g.state.agenda.len() - 1;
    Cx { g, frame, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn put(g: &mut Game, def: &'static CardDef, player: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), player, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

/// `def`'s lasting replacement effect until end of turn, made by `player`.
fn lasting(g: &mut Game, def: &'static CardDef, player: PlayerId) {
    let source = put(g, def, player);
    let timestamp = g.state.timestamp();
    let kind = EffectKind::Replacement { card: g.cards.id_of(def), index: 0, to: Target::None, into: Target::None, value: 0 };
    g.state.effect_push(ContinuousEffect { source, affected: source, controller: player, kind, duration: Duration::EndOfTurn, timestamp, words: Words::NONE });
}

fn lost(g: &Game) -> Vec<bool> {
    g.state.players.iter().map(|p| p.lost).collect()
}

/// CR 704.5a, 614.6, 614.5: a player with 0 life doesn't lose, what is done instead is done, and the next loss of the turn is not
/// replaced.
#[test]
fn the_next_loss_is_replaced_and_the_one_after_it_is_not() {
    let mut g = game(2);
    lasting(&mut g, &REVERSAL, P1);
    g.state.update_player(P1, |p| p.life = 0);
    assert!(settle::state_based_actions(&mut cx(&mut g)).expect("nothing asked"), "the check did something");
    assert_eq!((lost(&g), g.state.player(P1).life), (vec![false, false], 1));
    assert!(!settle::state_based_actions(&mut cx(&mut g)).expect("nothing asked"), "nothing is left to do");
    g.state.update_player(P1, |p| p.life = 0);
    assert!(settle::state_based_actions(&mut cx(&mut g)).expect("nothing asked"));
    assert_eq!(lost(&g), [true, false]);
}

/// CR 704.5b: the draw from an empty library that would have lost the player the game is past once the loss is replaced.
#[test]
fn a_replaced_loss_for_an_empty_library_is_not_had_again() {
    let mut g = game(2);
    lasting(&mut g, &REVERSAL, P1);
    g.state.update_player(P1, |p| p.drew_from_empty = true);
    settle::state_based_actions(&mut cx(&mut g)).expect("nothing asked");
    settle::state_based_actions(&mut cx(&mut g)).expect("nothing asked");
    assert_eq!((lost(&g), g.state.player(P1).life), (vec![false, false], 1));
}

/// CR 104.3b, 704.3: of players who would lose together, the one whose loss is replaced is left, and has won (CR 104.2a) though
/// what is done instead is still to come.
#[test]
fn a_player_whose_loss_is_replaced_wins_when_the_others_lose() {
    let mut g = game(2);
    lasting(&mut g, &REVERSAL, P1);
    for player in [P1, P2] {
        g.state.update_player(player, |p| p.life = 0);
    }
    settle::state_based_actions(&mut cx(&mut g)).expect("nothing asked");
    assert_eq!(lost(&g), [false, true]);
    assert!(g.state.is_over());
}

/// CR 104.3e: "[a player] loses the game" is replaced too, for its player only; a concession is not (CR 104.3a).
#[test]
fn an_effects_loss_is_replaced_and_a_concession_is_not() {
    let mut g = game(3);
    lasting(&mut g, &REVERSAL, P1);
    ops::lose_game_together(&mut cx(&mut g), &[P1, P2]);
    assert_eq!((lost(&g), g.state.player(P1).life), (vec![false, true, false], 1));
    let mut g = game(3);
    lasting(&mut g, &REVERSAL, P1);
    ops::concede(&mut cx(&mut g), P1);
    assert_eq!(lost(&g), [true, false, false]);
}

/// CR 614.17c: a loss that can't happen is not replaced, so the effect is not used up by it.
#[test]
fn a_loss_that_cannot_happen_uses_nothing_up() {
    let mut g = game(2);
    put(&mut g, &ANGEL, P1);
    lasting(&mut g, &REVERSAL, P1);
    g.state.update_player(P1, |p| p.life = 0);
    settle::state_based_actions(&mut cx(&mut g)).expect("nothing asked");
    assert_eq!((lost(&g), g.state.player(P1).life, g.state.effects.len()), (vec![false, false], 0, 1));
}

/// The tokens a creation of `n` Clues by `player` comes to: how many Clues, Foods and Treasures, for each player who controls them.
/// `player` is still who creates them.
fn made(g: &mut Game, player: PlayerId, n: usize) -> Vec<[usize; 3]> {
    let asked = vec![(g.cards.id_of(&CLUE), None, player); n];
    let mut cx = cx(g);
    let tokens = token_batch(&mut cx, &asked).map_or_else(|| asked.iter().map(NewToken::asked).collect(), |(tokens, _)| tokens);
    let left = cx.s().agenda.last().expect("the run").answers.len() - cx.cursor;
    assert_eq!(left, 0, "every answer was asked for");
    assert!(cx.s().agenda.last().expect("the run").pending.is_none(), "every question was answered");
    assert!(tokens.iter().all(|t| t.creator == player));
    let kinds = [&CLUE, &FOOD, &TREASURE].map(|def| g.cards.id_of(def));
    g.state.seats().map(|p| kinds.map(|kind| tokens.iter().filter(|t| t.card == kind && t.controller == p).count())).collect()
}

/// CR 614.1a: the effect's controller chooses which way it goes, once for all the tokens of the event; doubled before or after, it
/// is one choice.
#[test]
fn one_way_is_chosen_for_all_the_tokens_of_an_event() {
    for (way, expected) in [(0, [0, 2, 0]), (1, [0, 0, 2])] {
        let mut g = game(2);
        put(&mut g, &EITHER, P1);
        answering(&mut g, &[(P1, Answer::Modes(vec![way]))]);
        assert_eq!(made(&mut g, P1, 2), [expected, [0; 3]]);
    }
    for first in [0, 1] {
        let mut g = game(2);
        put(&mut g, &EITHER, P1);
        put(&mut g, &DOUBLER, P1);
        let order = (P1, Answer::Index(first));
        let way = (P1, Answer::Modes(vec![1]));
        answering(&mut g, &[order, way]);
        assert_eq!(made(&mut g, P1, 2), [[0, 0, 4], [0; 3]], "effect {first} first");
    }
}

/// CR 616.1b: whose control the tokens are created under comes first, unordered with the doublers: the doubler of the player who
/// would have created them has nothing to apply to, and that of the player who does has.
#[test]
fn whose_control_tokens_are_created_under_comes_before_the_doublers() {
    let mut g = game(2);
    lasting(&mut g, &CUTPURSE, P1);
    put(&mut g, &DOUBLER, P2);
    assert_eq!(made(&mut g, P2, 1), [[1, 0, 0], [0; 3]]);
    put(&mut g, &DOUBLER, P1);
    assert_eq!(made(&mut g, P2, 1), [[2, 0, 0], [0; 3]]);
    assert_eq!(made(&mut g, P1, 1), [[2, 0, 0], [0; 3]], "their own are created as they were");
}

/// CR 111.2, 701.7a: the player who would have created them still creates the tokens and owns them; the effect gives away their
/// control alone. "If you would create" is about that player, "you created a token this turn" as well.
#[test]
fn tokens_created_under_anothers_control_are_their_creators_own() {
    let mut g = game(2);
    lasting(&mut g, &CUTPURSE, P1);
    let clue = g.cards.id_of(&CLUE);
    let made_now = ops::create_tokens(&mut cx(&mut g), clue, P2, 1, false).expect("nothing asked");
    let token = g.state.obj(made_now[0]);
    assert_eq!((token.owner, token.controller), (P2, P1));
    let cx = cx(&mut g);
    let created = |cx: &Cx, player| cantrip_mechanics::history::created_a_token_this_turn(cx, player);
    assert_eq!([created(&cx, P1), created(&cx, P2)], [false, true]);

    // P1's own "if you would create" has nothing to apply to, and P2's applies.
    let mut g = game(2);
    lasting(&mut g, &CUTPURSE, P1);
    put(&mut g, &EITHER, P1);
    assert_eq!(made(&mut g, P2, 1), [[1, 0, 0], [0; 3]]);
    put(&mut g, &EITHER, P2);
    answering(&mut g, &[(P2, Answer::Modes(vec![0]))]);
    assert_eq!(made(&mut g, P2, 1), [[0, 1, 0], [0; 3]]);
}

/// CR 616.1, 616.1f, 614.5: two opposing effects each apply once, so the tokens are under the control they would have been; with a
/// third player creating them, the player who would control them as things stand chooses which of the effects of two others applies.
#[test]
fn opposing_effects_of_whose_control_each_apply_once() {
    let mut g = game(2);
    lasting(&mut g, &CUTPURSE, P1);
    lasting(&mut g, &CUTPURSE, P2);
    assert_eq!(made(&mut g, P2, 1), [[0; 3], [1, 0, 0]]);
    let mut g = game(3);
    lasting(&mut g, &CUTPURSE, P1);
    lasting(&mut g, &CUTPURSE, P2);
    // P3 gives them to P2, from whom P1's effect, the only one left, takes them.
    answering(&mut g, &[(P3, Answer::Index(1))]);
    assert_eq!(made(&mut g, P3, 1), [[1, 0, 0], [0; 3], [0; 3]]);
}

/// CR 616.1, 700.1: "each token that would be created" is about each token, so of three the player chooses for each alone, and the
/// tokens go to different players. What applies next applies to each player's own: P1's doubler to the two P1 has, and each token made
/// is still for a place of those asked for.
#[test]
fn of_several_effects_of_whose_control_one_is_chosen_for_each_token() {
    let mut g = game(3);
    lasting(&mut g, &CUTPURSE, P1);
    lasting(&mut g, &CUTPURSE, P2);
    put(&mut g, &DOUBLER, P1);
    // The first token goes by P2's effect to P1, the second by P1's to P2, and the third as the first.
    let answers = [(P3, Answer::Index(1)), (P3, Answer::Index(0)), (P3, Answer::Index(1))];
    answering(&mut g, &answers);
    assert_eq!(made(&mut g, P3, 3), [[4, 0, 0], [1, 0, 0], [0; 3]]);

    answering(&mut g, &answers);
    let asked = vec![(g.cards.id_of(&CLUE), None, P3); 3];
    let (tokens, stands_for) = token_batch(&mut cx(&mut g), &asked).expect("they changed hands");
    assert_eq!(tokens.iter().map(|t| t.controller).collect::<Vec<_>>(), [P1, P1, P2, P1, P1]);
    assert_eq!(stands_for, [Some(0), Some(0), Some(1), Some(2), Some(2)]);
}
