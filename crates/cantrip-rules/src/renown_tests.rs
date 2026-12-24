//! `Game::renown` (CR 702.112a, 702.112b) on a test creature: the counters and the designation together, once for each object,
//! and nothing for a card that is not on the battlefield.

use crate::{Cx, Game, Setup};
use cantrip_api::Game as Rules;
use cantrip_api::*;
use std::hash::{Hash, Hasher};

static BEAR: CardDef =
    CardDef { name: "Renown Test Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

const YOU: PlayerId = PlayerId(0);

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR])));
    Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() })
}

fn bear(game: &mut Game, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(&BEAR), YOU, zone));
    game.state.zone_push(zone, id);
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: Some(YOU), producing: None, reached: None }
}

fn state_hash(game: &Game) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    game.state.hash(&mut hasher);
    hasher.finish()
}

fn plus_ones(game: &Game, id: ObjectId) -> i32 {
    game.state.obj(id).counters(CounterKind::PlusOne)
}

fn times_renowned(game: &Game) -> usize {
    game.log.iter().filter(|record| matches!(record.event, Event::Renowned { .. })).count()
}

#[test]
fn a_creature_becomes_renowned_once_and_gets_its_counters_once() {
    let mut game = game();
    let id = bear(&mut game, Zone::BATTLEFIELD);
    assert!(!Query::is_renowned(&cx(&mut game), id));
    cx(&mut game).renown(id, 2);
    assert!(Query::is_renowned(&cx(&mut game), id));
    assert_eq!((plus_ones(&game, id), times_renowned(&game)), (2, 1));
    cx(&mut game).renown(id, 2);
    assert_eq!((plus_ones(&game, id), times_renowned(&game)), (2, 1), "a renowned creature gets nothing more (CR 702.112c)");
}

#[test]
fn a_card_in_a_graveyard_does_not_become_renowned() {
    let mut game = game();
    let id = bear(&mut game, Zone::graveyard(YOU));
    cx(&mut game).renown(id, 1);
    assert!(!game.state.obj(id).marks.renowned);
    assert_eq!((plus_ones(&game, id), times_renowned(&game)), (0, 0));
}

#[test]
fn being_renowned_is_part_of_the_hashed_state() {
    let mut game = game();
    let id = bear(&mut game, Zone::BATTLEFIELD);
    let before = state_hash(&game);
    game.state.update_obj(id, |o| o.marks.renowned = true);
    assert_ne!(before, state_hash(&game));
}
