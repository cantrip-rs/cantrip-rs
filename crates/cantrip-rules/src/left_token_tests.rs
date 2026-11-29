//! A token that has left the battlefield can't move to another zone or come back onto the battlefield: if it would, it
//! remains in its current zone instead (CR 111.8), until the state-based actions end it there (CR 111.7, 704.5d). No zone
//! changes, so nothing is recorded and no object is made. Every move verb of `Game` is given such a token - in a library,
//! a graveyard, exile and a hand - and moves nothing, as a card in the same zone beside it is moved. Nor is anything of an
//! entering asked or applied for one put onto the battlefield: an Aura's host, a Clone's "enter as a copy".

use crate::{Cx, Game, Setup};
use cantrip_api::Game as _;
use cantrip_api::*;

const P0: PlayerId = PlayerId(0);

static CARD: CardDef = CardDef { name: "Token card", types: TypeSet::of(&[CardType::Creature]), ..CardDef::BLANK };

fn creature_on_the_battlefield(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if q.is_on_battlefield(id) && q.chars(id).is(CardType::Creature))
}

/// An Aura with "enchant creature": put onto the battlefield, its owner would choose what it enchants (CR 303.4f).
static AURA: CardDef = CardDef {
    name: "Token aura",
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    enchant: Some(target(creature_on_the_battlefield)),
    ..CardDef::BLANK
};

fn asked_as_it_enters(_: &mut dyn cantrip_api::Game, _: &mut Entering) -> Result<(), Suspend> {
    panic!("a token that has left the battlefield has no entering: none of its \"as this enters\" replacements is applied (CR 111.8)")
}

/// A creature with "you may have this enter as a copy of ..." (CR 707.9), the replacement that it enters by.
static CLONE: CardDef = CardDef { name: "Token clone", types: TypeSet::of(&[CardType::Creature]), enters_as_copy: Some(asked_as_it_enters), ..CardDef::BLANK };

fn table() -> &'static CardTable {
    Box::leak(Box::new(CardTable::new([&CARD, &AURA, &CLONE])))
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// A game with `cards` cards in P0's library, and a token P0 owns that has left the battlefield for `zone` (on top of the
/// library for a library) by the verb a card would use: the token there.
fn left_token(zone: Zone, cards: usize) -> (Game, ObjectId) {
    left_token_of(&CARD, zone, cards)
}

/// `left_token`, the token one of `def`.
fn left_token_of(def: &'static CardDef, zone: Zone, cards: usize) -> (Game, ObjectId) {
    let table = table();
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    let card = table.id_of(&CARD);
    for _ in 0..cards {
        let id = game.state.push_obj(Obj::new(card, P0, Zone::library(P0)));
        game.state.zone_push(Zone::library(P0), id);
    }
    let mut obj = Obj::new(table.id_of(def), P0, Zone::BATTLEFIELD);
    obj.token = true;
    let token = game.state.push_obj(obj);
    game.state.zone_push(Zone::BATTLEFIELD, token);
    let left = {
        let mut cx = cx(&mut game);
        if zone.is(ZoneKind::Library) { cx.put_into_library(&[token], LibraryPlace::Top)[0] } else { cx.move_to(token, zone) }
    };
    assert_eq!(game.state.obj(left).zone, zone, "the token left the battlefield for {zone:?}");
    assert!(game.state.obj(left).token && game.state.obj(left).left_battlefield_token());
    (game, left)
}

/// Every zone's contents, the objects and the records: what a move would change.
fn snapshot(game: &Game) -> (Vec<Vec<ObjectId>>, usize, usize) {
    let mut zones = Vec::new();
    for p in [P0, PlayerId(1)] {
        for zone in [Zone::library(p), Zone::hand(p), Zone::graveyard(p), Zone::exile(p)] {
            zones.push(game.state.zone(zone).to_vec());
        }
    }
    zones.push(game.state.zone(Zone::BATTLEFIELD).to_vec());
    zones.push(game.state.zone(Zone::STACK).to_vec());
    (zones, game.state.objects.len(), game.log.len())
}

fn zones() -> [Zone; 4] {
    [Zone::library(P0), Zone::graveyard(P0), Zone::exile(P0), Zone::hand(P0)]
}

/// `act` on a token that left the battlefield for `zone` moves nothing: the game is as it was, the token where it was.
fn stays<T: std::fmt::Debug>(zone: Zone, act: impl FnOnce(&mut Cx, ObjectId) -> T, expect: impl FnOnce(ObjectId, T)) {
    stays_of(&CARD, zone, act, expect)
}

/// `stays`, the token one of `def`.
fn stays_of<T: std::fmt::Debug>(def: &'static CardDef, zone: Zone, act: impl FnOnce(&mut Cx, ObjectId) -> T, expect: impl FnOnce(ObjectId, T)) {
    let (mut game, token) = left_token_of(def, zone, 0);
    let before = snapshot(&game);
    let answer = act(&mut cx(&mut game), token);
    assert_eq!(snapshot(&game), before, "a token that left the battlefield stays in {zone:?} (CR 111.8): no zone, object or record changes");
    assert_eq!(game.state.obj(token).zone, zone);
    expect(token, answer);
}

fn none<T: std::fmt::Debug>(_: ObjectId, answer: Vec<T>) {
    assert!(answer.is_empty(), "nothing moved: {answer:?}");
}

#[test]
fn it_moves_to_no_other_zone() {
    for from in zones() {
        for to in zones().into_iter().filter(|&to| to != from) {
            stays(from, |cx, token| cx.move_to(token, to), |token, got| assert_eq!(got, token));
            stays(from, |cx, token| cx.move_together(&[(token, to)], MoveReason::Other), none);
        }
        stays(from, |cx, token| cx.exile_all(&[token]), none);
        stays(from, |cx, token| cx.put_into_graveyard(&[token]), none);
        stays(from, |cx, token| cx.return_to_hand(&[token]), none);
        stays(from, |cx, token| cx.put_into_library(&[token], LibraryPlace::Top), none);
        stays(from, |cx, token| cx.put_into_library(&[token], LibraryPlace::Bottom), none);
    }
}

#[test]
fn it_comes_back_onto_the_battlefield_by_no_verb() {
    for from in zones() {
        stays(from, |cx, token| cx.put_onto_battlefield(token, P0, false), |token, got| assert_eq!(got, Ok(token)));
        stays(from, |cx, token| cx.put_onto_battlefield_by(token, P0, false, P0), |token, got| assert_eq!(got, Ok(token)));
        stays(from, |cx, token| cx.put_onto_battlefield_with_counters(token, P0, false, &[(CounterKind::PlusOne, 1)]), |token, got| {
            assert_eq!(got, Ok(token))
        });
        stays(from, |cx, token| cx.put_onto_battlefield_attacking(token, P0, Target::Player(PlayerId(1)), &[]), |token, got| {
            assert_eq!(got, Ok(token))
        });
        stays(from, |cx, token| cx.put_all_onto_battlefield(&[(token, P0)]), |_, got| assert_eq!(got, Ok(Vec::new())));
        stays(from, |cx, token| cx.put_onto_battlefield_face_down(token, P0, FaceDown::Manifested, false), |_, got| {
            assert_eq!(got, Ok(None))
        });
    }
}

/// An Aura token that has left the battlefield, with two creatures it could enchant there: putting it back asks nothing -
/// no entering, so no choice of what it enchants (CR 303.4f) - and moves nothing (CR 111.8).
#[test]
fn an_aura_token_is_asked_for_no_host() {
    for from in zones() {
        let (mut game, token) = left_token_of(&AURA, from, 0);
        let creature = table().id_of(&CARD);
        for _ in 0..2 {
            let id = game.state.push_obj(Obj::new(creature, P0, Zone::BATTLEFIELD));
            game.state.zone_push(Zone::BATTLEFIELD, id);
        }
        let before = snapshot(&game);
        assert_eq!(cx(&mut game).put_onto_battlefield(token, P0, false), Ok(token));
        assert_eq!(cx(&mut game).put_all_onto_battlefield(&[(token, P0)]), Ok(Vec::new()));
        assert_eq!(snapshot(&game), before, "the Aura token stays in {from:?} (CR 111.8)");
    }
}

/// A token with an "as this enters" replacement (a Clone's) that has left the battlefield: no verb applies it, for it
/// enters by none (CR 111.8, 614.12).
#[test]
fn a_clone_token_applies_no_entering_replacement() {
    for from in zones() {
        stays_of(&CLONE, from, |cx, token| cx.put_onto_battlefield(token, P0, false), |token, got| assert_eq!(got, Ok(token)));
        stays_of(&CLONE, from, |cx, token| cx.put_onto_battlefield_with_counters(token, P0, false, &[(CounterKind::PlusOne, 1)]), |token, got| {
            assert_eq!(got, Ok(token))
        });
        stays_of(&CLONE, from, |cx, token| cx.put_all_onto_battlefield(&[(token, P0)]), |_, got| assert_eq!(got, Ok(Vec::new())));
        // Put onto the battlefield attached to a creature there, which a creature enters unattached to (CR 301.5e).
        let (mut game, token) = left_token_of(&CLONE, from, 0);
        let host = game.state.push_obj(Obj::new(table().id_of(&CARD), P0, Zone::BATTLEFIELD));
        game.state.zone_push(Zone::BATTLEFIELD, host);
        let before = snapshot(&game);
        assert_eq!(cx(&mut game).put_onto_battlefield_attached(token, P0, host), Ok(None));
        assert_eq!(cx(&mut game).put_all_onto_battlefield_attached(&[(token, P0, host)]), Ok(vec![None]));
        assert_eq!(snapshot(&game), before, "the Clone token stays in {from:?} (CR 111.8)");
    }
}

/// The control: a card beside the token in the same zone, moved by the same verb in the same instruction, does move.
#[test]
fn a_card_moved_with_it_moves_alone() {
    for from in zones() {
        let (mut game, token) = left_token(from, 0);
        let card = game.state.push_obj(Obj::new(game.state.obj(token).card, P0, from));
        game.state.zone_push(from, card);
        let to = if from.is(ZoneKind::Exile) { Zone::graveyard(P0) } else { Zone::exile(P0) };
        let moved = cx(&mut game).move_together(&[(token, to), (card, to)], MoveReason::Other);
        assert_eq!(moved.len(), 1, "only the card moves");
        assert!(!game.state.obj(moved[0]).token);
        assert_eq!(game.state.zone(to), &moved[..]);
        assert_eq!(game.state.zone(from), &[token], "the token stays in {from:?}");
        let entered = cx(&mut game).put_all_onto_battlefield(&[(token, P0), (moved[0], P0)]).unwrap();
        assert_eq!(entered.len(), 1, "only the card enters");
        assert_eq!(game.state.zone(Zone::BATTLEFIELD), &entered[..]);
        assert_eq!(game.state.zone(from), &[token]);
    }
}

/// A phased-out token is still on the battlefield (CR 702.26d), and a token on the battlefield leaves it: neither is one
/// that has left.
#[test]
fn a_token_on_the_battlefield_has_not_left_it() {
    let mut obj = Obj::new(table().id_of(&CARD), P0, Zone::BATTLEFIELD);
    obj.token = true;
    assert!(!obj.left_battlefield_token());
    obj.zone = Zone::PHASED_OUT;
    assert!(!obj.left_battlefield_token());
    obj.zone = Zone::GONE;
    assert!(!obj.left_battlefield_token(), "one that ceased to exist is in no zone");
    obj.zone = Zone::exile(P0);
    assert!(obj.left_battlefield_token());
    obj.token = false;
    assert!(!obj.left_battlefield_token(), "a card is no token");
}
