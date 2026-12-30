//! A token is no card (CR 108.2b). One put into a library stays there until the state-based actions end it (CR 111.7),
//! and while it does, the top card of that library is the highest card under it: what a draw draws (CR 121.1) and a mill
//! mills (CR 701.17a). A library holding only tokens has no cards in it, so a player drawing from it drew from an empty
//! library (CR 121.4, 704.5b). (A token copy of Gandalf, Wandering Wizard shuffling itself in and drawing three drew
//! itself.)

use crate::{Cx, Game, Setup};
use cantrip_api::Game as _;
use cantrip_api::*;

const P0: PlayerId = PlayerId(0);

static CARD: CardDef = CardDef { name: "Library card", types: TypeSet::of(&[CardType::Creature]), ..CardDef::BLANK };

fn table() -> &'static CardTable {
    Box::leak(Box::new(CardTable::new([&CARD])))
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// A game with `cards` cards in P0's library and a token P0 owns put on top of it from the battlefield: the cards, top
/// first, and the token.
fn token_on_top(cards: usize) -> (Game, Vec<ObjectId>, ObjectId) {
    let table = table();
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let card = table.id_of(&CARD);
    let mut library = Vec::new();
    for _ in 0..cards {
        let id = game.state.push_obj(Obj::new(card, P0, Zone::library(P0)));
        game.state.zone_push(Zone::library(P0), id);
        library.push(id);
    }
    let mut obj = Obj::new(card, P0, Zone::BATTLEFIELD);
    obj.token = true;
    let token = game.state.push_obj(obj);
    game.state.zone_push(Zone::BATTLEFIELD, token);
    let token = cx(&mut game).put_into_library(&[token], LibraryPlace::Top)[0];
    // The game was dealt from empty decks: nobody has drawn from this library yet.
    game.state.update_player(P0, |p| p.drew_from_empty = false);
    assert_eq!(game.state.zone(Zone::library(P0)).first(), Some(&token), "the token is on top of the library");
    assert!(game.state.obj(token).token);
    (game, library, token)
}

#[test]
fn the_top_card_is_the_highest_card_under_a_token() {
    let (game, library, _) = token_on_top(2);
    assert_eq!(game.state.library_top(P0), Some(library[0]));
    assert_eq!(game.state.library_cards(P0).collect::<Vec<_>>(), library);
    let (game, _, _) = token_on_top(0);
    assert_eq!(game.state.library_top(P0), None, "a library holding only a token has no cards in it");
}

#[test]
fn a_draw_draws_the_card_under_the_token() {
    let (mut game, library, token) = token_on_top(2);
    cx(&mut game).draw(P0, 1);
    let hand = game.state.zone(Zone::hand(P0)).to_vec();
    assert_eq!(hand.len(), 1, "one card drawn");
    assert_eq!(game.state.obj(library[0]).became, Some(hand[0]), "the card under the token is drawn (CR 121.1)");
    assert!(!game.state.obj(hand[0]).token);
    assert_eq!(game.state.zone(Zone::library(P0)), &[token, library[1]], "the token stays on top");
    assert!(!game.state.player(P0).drew_from_empty);
    assert_eq!(cantrip_api::Query::history(&game).count(EventQuery::kind(EventMask::DREW).player(P0)), 1);
}

#[test]
fn a_draw_from_a_library_of_tokens_is_a_draw_from_an_empty_library() {
    let (mut game, _, token) = token_on_top(0);
    cx(&mut game).draw(P0, 1);
    assert!(game.state.zone(Zone::hand(P0)).is_empty(), "nothing is drawn");
    assert_eq!(game.state.zone(Zone::library(P0)), &[token]);
    assert!(game.state.player(P0).drew_from_empty, "the player drew from a library with no cards in it (CR 121.4, 704.5b)");
    assert_eq!(cantrip_api::Query::history(&game).count(EventQuery::kind(EventMask::DREW).player(P0)), 0);
}

#[test]
fn a_mill_mills_the_cards_under_the_token() {
    let (mut game, library, token) = token_on_top(3);
    let milled = cx(&mut game).mill(P0, 2);
    assert_eq!(milled.len(), 2, "two cards milled (CR 701.17a)");
    assert_eq!(game.state.obj(library[0]).became.map(|n| game.state.obj(n).zone), Some(Zone::graveyard(P0)));
    assert_eq!(game.state.obj(library[1]).became.map(|n| game.state.obj(n).zone), Some(Zone::graveyard(P0)));
    assert_eq!(game.state.zone(Zone::library(P0)), &[token, library[2]], "the token stays, the third card under it");
}

fn a_card_would_be_binned(_: &dyn Query, _: &Asker, p: &Proposal) -> bool {
    matches!(p, Proposal::ZoneChange(z) if z.to.is(ZoneKind::Graveyard))
}

fn sent_to<const KIND: u8>(q: &dyn Query, _: &Asker, p: &mut Proposal) {
    if let Proposal::ZoneChange(z) = p {
        let owner = q.obj(z.object).owner;
        z.to = [Zone::exile(owner), Zone::COMMAND, Zone::hand(owner), Zone::library(owner)][KIND as usize];
    }
}

const fn sends(name: &'static str, replacements: &'static [ReplacementDef]) -> CardDef {
    CardDef { name, types: TypeSet::of(&[CardType::Enchantment]), replacements, ..CardDef::BLANK }
}

const fn sent<const KIND: u8>() -> ReplacementDef {
    replacement(ReplacementKind::ZoneChange, a_card_would_be_binned, sent_to::<KIND>, "sent elsewhere")
}

static TO_EXILE: CardDef = sends("Library cards to exile", &[sent::<0>()]);
static TO_COMMAND: CardDef = sends("Library cards to the command zone", &[sent::<1>()]);
static TO_HAND: CardDef = sends("Library cards to a hand", &[sent::<2>()]);
static TO_LIBRARY: CardDef = sends("Library cards to a library", &[sent::<3>()]);

/// A milled card is found in the zone it moved to if that zone is public (CR 701.17c, 400.2), whichever it is; it was milled wherever it
/// went (the owner's ruling, 2026-12-29).
#[test]
fn a_mill_returns_the_cards_that_went_to_a_public_zone() {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&CARD, &TO_EXILE, &TO_COMMAND, &TO_HAND, &TO_LIBRARY])));
    let cases: [(Option<&'static CardDef>, Option<Zone>); 5] = [
        (None, Some(Zone::graveyard(P0))),
        (Some(&TO_EXILE), Some(Zone::exile(P0))),
        (Some(&TO_COMMAND), Some(Zone::COMMAND)),
        (Some(&TO_HAND), None),
        (Some(&TO_LIBRARY), None),
    ];
    for (sender, found) in cases {
        let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
        for (def, zone) in [(Some(&CARD), Zone::library(P0)), (sender, Zone::BATTLEFIELD)] {
            let Some(def) = def else { continue };
            let id = game.state.push_obj(Obj::new(table.id_of(def), P0, zone));
            game.state.zone_push(zone, id);
        }
        let result = cx(&mut game).mill_result(P0, 1);
        assert_eq!((result.milled.len(), result.count), (1, 1), "{:?}", sender.map(|s| s.name));
        assert_eq!(result.cards.iter().map(|&id| game.state.obj(id).zone).collect::<Vec<_>>(), Vec::from_iter(found), "{:?}", sender.map(|s| s.name));
    }
}
