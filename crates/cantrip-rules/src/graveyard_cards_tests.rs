//! A token is no card (CR 108.2b), nor is a copy of a card. One that goes to a graveyard stays there until the state-based actions
//! end it (CR 111.7), after the rest of the spell or ability that put it there: what counts or chooses the cards of that
//! graveyard meanwhile leaves it out.

use crate::{Cx, Game, Setup};
use cantrip_api::Game as _;
use cantrip_api::*;

const P0: PlayerId = PlayerId(0);

static CARD: CardDef = CardDef { name: "Graveyard card", types: TypeSet::of(&[CardType::Creature]), ..CardDef::BLANK };

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn put(game: &mut Game, zone: Zone, token: bool, card_copy: bool) -> ObjectId {
    let mut obj = Obj::new(game.cards.id_of(&CARD), P0, zone);
    (obj.token, obj.card_copy) = (token, card_copy);
    let id = game.state.push_obj(obj);
    game.state.zone_push(zone, id);
    id
}

#[test]
fn a_sacrificed_token_is_no_card_of_the_graveyard_it_is_still_in() {
    let table = Box::leak(Box::new(CardTable::new([&CARD])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let first = put(&mut game, Zone::graveyard(P0), false, false);
    let copy = put(&mut game, Zone::graveyard(P0), false, true);
    let (token, creature) = (put(&mut game, Zone::BATTLEFIELD, true, false), put(&mut game, Zone::BATTLEFIELD, false, false));
    let mut cx = cx(&mut game);
    cx.sacrifice(P0, &[token, creature]);
    let (token, creature) = (cx.obj(token).became.expect("it moved"), cx.obj(creature).became.expect("it moved"));
    let there = cx.state().zone(Zone::graveyard(P0));
    assert!(there.len() == 4 && [first, copy, token, creature].iter().all(|id| there.contains(id)), "the token is there until the state-based actions");
    assert_eq!(cx.state().graveyard_cards(P0).collect::<Vec<_>>(), vec![first, creature]);
    assert_eq!(cx.graveyard_of(P0), vec![first, creature]);
}
