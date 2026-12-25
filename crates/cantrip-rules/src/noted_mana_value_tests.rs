//! "Note the mana value of each card as it's put into exile" (`CardDef::notes_exiled_mana_values`): what is noted, by which
//! permanents, and for how long.

use crate::entering_judged_tests::{cx, put};
use crate::ops::{self, Moving};
use crate::{Cx, Game, Setup};
use cantrip_api::*;

const BODY: CardDef = CardDef { types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), ..CardDef::BLANK };
static NOTER: CardDef = CardDef { name: "Noted Noter", notes_exiled_mana_values: true, ..BODY };
/// "Creatures lose all abilities."
static HUSH: CardDef = CardDef {
    name: "Noted Hush",
    types: TypeSet::of(&[CardType::Enchantment]),
    statics: &[loses_all_abilities(|_, _, _, chars| chars.is(CardType::Creature), "Creatures lose all abilities.")],
    ..CardDef::BLANK
};
static TWO: CardDef = CardDef { name: "Noted Two", cost: mana("{2}"), ..BODY };
static FOUR: CardDef = CardDef { name: "Noted Four", cost: mana("{4}"), ..BODY };
static X_THREE: CardDef = CardDef { name: "Noted X Three", cost: mana("{X}{3}"), ..BODY };

const P0: PlayerId = PlayerId(0);

fn game() -> (Game, &'static CardTable) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&NOTER, &HUSH, &TWO, &FOUR, &X_THREE])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    game.state.turn.number = 1;
    (game, table)
}

fn exile(cx: &mut Cx, ids: &[ObjectId]) {
    let moves: Vec<Moving> = ids.iter().map(|&id| Moving::to(id, Zone::exile(P0))).collect();
    ops::move_together(cx, &moves, ZoneReason::Other);
}

/// The greatest of the turn, whichever came first and from any zone, {X} being 0 in exile; a later turn has none of it.
#[test]
fn it_notes_the_greatest_of_the_turn() {
    let (mut game, table) = game();
    let noter = put(&mut game, table, &NOTER, Zone::BATTLEFIELD, P0);
    let two = put(&mut game, table, &TWO, Zone::BATTLEFIELD, P0);
    let four = put(&mut game, table, &FOUR, Zone::graveyard(P0), P0);
    let three = put(&mut game, table, &X_THREE, Zone::hand(P0), P0);
    let last = put(&mut game, table, &TWO, Zone::library(P0), P0);
    game.state.update_obj(three, |o| o.x = 5);
    let mut cx = cx(&mut game);
    assert_eq!(cx.s().greatest_noted_this_turn(noter), 0);
    exile(&mut cx, &[three]);
    assert_eq!(cx.s().greatest_noted_this_turn(noter), 3);
    exile(&mut cx, &[two, four]);
    assert_eq!(cx.s().greatest_noted_this_turn(noter), 4);
    cx.st().turn.number = 2;
    assert_eq!(cx.s().greatest_noted_this_turn(noter), 0);
    exile(&mut cx, &[last]);
    assert_eq!(cx.s().greatest_noted_this_turn(noter), 2);
}

/// A token is no card, and neither a move to another zone nor what was exiled before it was there is noted.
#[test]
fn it_notes_only_cards_and_only_those_put_into_exile_while_it_is_there() {
    let (mut game, table) = game();
    let early = put(&mut game, table, &FOUR, Zone::graveyard(P0), P0);
    let token = put(&mut game, table, &FOUR, Zone::BATTLEFIELD, P0);
    let dying = put(&mut game, table, &FOUR, Zone::BATTLEFIELD, P0);
    game.state.update_obj(token, |o| o.token = true);
    let mut on = cx(&mut game);
    exile(&mut on, &[early]);
    let noter = put(&mut game, table, &NOTER, Zone::BATTLEFIELD, P0);
    let mut on = cx(&mut game);
    exile(&mut on, &[token]);
    ops::move_together(&mut on, &[Moving::to(dying, Zone::graveyard(P0))], ZoneReason::Other);
    assert_eq!(on.s().greatest_noted_this_turn(noter), 0);
}

/// One that has lost its abilities notes nothing.
#[test]
fn it_notes_nothing_without_its_abilities() {
    let (mut game, table) = game();
    let noter = put(&mut game, table, &NOTER, Zone::BATTLEFIELD, P0);
    put(&mut game, table, &HUSH, Zone::BATTLEFIELD, P0);
    let four = put(&mut game, table, &FOUR, Zone::graveyard(P0), P0);
    let mut on = cx(&mut game);
    exile(&mut on, &[four]);
    assert_eq!(on.s().greatest_noted_this_turn(noter), 0);
}

/// A card exiled face down has no mana value but 0 as it is put there (CR 406.3), linked to what exiled it or not.
#[test]
fn it_notes_zero_for_a_card_exiled_face_down() {
    let (mut game, table) = game();
    let noter = put(&mut game, table, &NOTER, Zone::BATTLEFIELD, P0);
    let four = put(&mut game, table, &FOUR, Zone::hand(P0), P0);
    let two = put(&mut game, table, &TWO, Zone::hand(P0), P0);
    let last = put(&mut game, table, &TWO, Zone::hand(P0), P0);
    let by = Linked { object: noter, text: game.state.obj(noter).card, acquired: Acquired::OWN };
    let mut on = cx(&mut game);
    ops::exile_face_down(&mut on, &[four], None);
    ops::exile_face_down(&mut on, &[two], Some(by));
    assert_eq!(on.s().greatest_noted_this_turn(noter), 0);
    ops::exile_with(&mut on, &[last], by, false);
    assert_eq!(on.s().greatest_noted_this_turn(noter), 2);
}

/// A smaller number changes nothing, each permanent keeps its own, and a greater one is taken back with the position.
#[test]
fn what_it_notes_is_part_of_the_position() {
    let (mut game, table) = game();
    let noter = put(&mut game, table, &NOTER, Zone::BATTLEFIELD, P0);
    let two = put(&mut game, table, &TWO, Zone::graveyard(P0), P0);
    let four = put(&mut game, table, &FOUR, Zone::graveyard(P0), P0);
    exile(&mut cx(&mut game), &[two]);
    let other = put(&mut game, table, &NOTER, Zone::BATTLEFIELD, P0);
    let (mark, before) = (game.state.mark(), game.state.clone());
    game.state.note_mana_value(noter, 1);
    assert_eq!(game.state.mark(), mark);
    exile(&mut cx(&mut game), &[four]);
    let noted = |game: &Game| [noter, other].map(|id| game.state.greatest_noted_this_turn(id));
    assert_eq!(noted(&game), [4, 4]);
    game.state.rollback(mark);
    assert_eq!(noted(&game), [2, 0]);
    assert!(game.state == before);
}
