//! Who may look at a card hideaway hid (CR 702.75a: "The player who controls the permanent that exiled this card may look at
//! this card in the exile zone"; its ruling: "Any player who has controlled a permanent with a hideaway ability since a card was
//! exiled with it may look at that card"), and at any card exiled face down (CR 406.3), over test cards.

use crate::{Cx, Game, Setup, ops};
use cantrip_api::*;

fn enchanted(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    q.state().obj(source).attached_to == Some(affected)
}

/// "You control enchanted permanent."
static MIND: CardDef = CardDef {
    name: "Hideaway Test Mind",
    types: TypeSet::of(&[CardType::Enchantment]),
    subtypes: SubtypeSet::of(&[Subtype::Aura]),
    statics: &[control_changing(enchanted, "")],
    ..CardDef::BLANK
};

static CAGE: CardDef = CardDef { name: "Hideaway Test Cage", types: TypeSet::of(&[CardType::Artifact]), ..CardDef::BLANK };

const A: PlayerId = PlayerId(0);
const B: PlayerId = PlayerId(1);
const C: PlayerId = PlayerId(2);

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

fn put(game: &mut Game, def: &'static CardDef, owner: PlayerId, zone: Zone) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), owner, zone));
    let timestamp = game.state.timestamp();
    game.state.update_obj(id, |o| o.timestamp = timestamp);
    game.state.zone_push(zone, id);
    game.state.see_statics();
    id
}

/// Three players, and A's Cage on the battlefield.
fn game() -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&MIND, &CAGE])));
    let mut game = Game::new(table, &Setup { decks: vec![Vec::new(); 3], ..Default::default() });
    let cage = put(&mut game, &CAGE, A, Zone::BATTLEFIELD);
    (game, cage)
}

/// Exiles a card of A's library face down with the Cage, as an ability `looker` controls does; hidden by hideaway or not.
fn exile(game: &mut Game, cage: ObjectId, looker: PlayerId, hideaway: bool) -> ObjectId {
    let card = put(game, &CAGE, A, Zone::library(A));
    let by = Linked { object: cage, text: game.state.obj(cage).card, acquired: Acquired::OWN };
    let mut cx = cx(game);
    let exiled = ops::exile_face_down(&mut cx, &[card], Some(by));
    ops::look_at(&mut cx, looker, &exiled);
    if hideaway {
        ops::controller_may_look(&mut cx, &exiled);
    }
    exiled[0]
}

/// `by`'s Aura takes the Cage. The Aura.
fn take(game: &mut Game, cage: ObjectId, by: PlayerId) -> ObjectId {
    let mind = put(game, &MIND, by, Zone::BATTLEFIELD);
    game.state.update_obj(mind, |o| o.attached_to = Some(cage));
    ops::settle_control(&mut cx(game));
    assert_eq!(game.state.obj(cage).controller, by);
    mind
}

fn seers(game: &Game, card: ObjectId) -> Vec<PlayerId> {
    game.state.seats().filter(|p| game.state.obj(card).seen_by & (1 << p.0) != 0).collect()
}

fn looks(game: &Game) -> usize {
    game.log.iter().filter(|r| matches!(r.event, Event::Looked { .. })).count()
}

/// Each card the Cage hid is B's to look at as B takes the Cage, and still is once it goes back; C never controlled it. A
/// card exiled face down with the Cage by anything but hideaway stays hidden from B. All of it is undone with the change.
#[test]
fn who_comes_to_control_the_permanent_may_look_and_goes_on_looking() {
    let (mut game, cage) = game();
    let hidden = [exile(&mut game, cage, A, true), exile(&mut game, cage, A, true)];
    let plain = exile(&mut game, cage, A, false);
    assert_eq!(looks(&game), 3, "A has looked at each once");
    let (before, mark) = (game.state.clone(), game.state.mark());
    let mind = take(&mut game, cage, B);
    assert_eq!(hidden.map(|c| seers(&game, c)), [vec![A, B], vec![A, B]]);
    assert_eq!(looks(&game), 5);
    ops::move_to(&mut cx(&mut game), mind, Zone::graveyard(B));
    assert_eq!(game.state.obj(cage).controller, A);
    assert_eq!(hidden.map(|c| seers(&game, c)), [vec![A, B], vec![A, B]]);
    assert_eq!(looks(&game), 5, "A knew them already");
    assert_eq!(seers(&game, plain), [A]);
    game.state.rollback(mark);
    assert_eq!(hidden.map(|c| seers(&game, c)), [vec![A], vec![A]]);
    assert!(game.state == before);
}

/// The hideaway ability is A's though B has taken the Cage before it resolves: A looked at the card (CR 406.3), and B controls
/// the permanent that exiled it.
#[test]
fn a_card_hidden_after_control_changed_is_both_players_to_look_at() {
    let (mut game, cage) = game();
    take(&mut game, cage, B);
    let hidden = exile(&mut game, cage, A, true);
    assert_eq!(seers(&game, hidden), [A, B]);
}

/// No one controls a permanent that has left, before the ability resolved or after: no one more may look.
#[test]
fn a_permanent_that_left_shows_its_card_to_no_one_more() {
    let (mut game, cage) = game();
    let mind = take(&mut game, cage, B);
    let before = exile(&mut game, cage, A, true);
    let returned = ops::move_to(&mut cx(&mut game), cage, Zone::graveyard(A));
    let after = exile(&mut game, cage, A, true);
    let new = ops::move_to(&mut cx(&mut game), returned, Zone::BATTLEFIELD);
    game.state.update_obj(mind, |o| o.attached_to = Some(new));
    ops::settle_control(&mut cx(&mut game));
    take(&mut game, new, C);
    assert_eq!(seers(&game, before), [A, B]);
    assert_eq!(seers(&game, after), [A], "a new object hid nothing (CR 400.7)");
}

/// A phased-out permanent is treated as though it does not exist (CR 702.26b): B, who took the Cage, may look at the card hidden
/// meanwhile only once the Cage has phased in.
#[test]
fn a_phased_out_permanent_shows_its_card_as_it_phases_in() {
    let (mut game, cage) = game();
    take(&mut game, cage, B);
    crate::phasing::phase_out(&mut cx(&mut game), &[cage], None, false);
    let hidden = exile(&mut game, cage, A, true);
    assert_eq!(seers(&game, hidden), [A]);
    crate::phasing::untap_step(&mut cx(&mut game), B);
    assert_eq!(game.state.obj(cage).controller, B);
    assert_eq!(seers(&game, hidden), [A, B]);
}

/// A face-down card in exile turned face up is the same object, still exiled with the Cage, and no longer hidden (CR 406.3,
/// 607.2a). One that has left exile is another object, and stays as it is (CR 400.7).
#[test]
fn an_exiled_card_turned_face_up_is_still_exiled_with_what_hid_it() {
    let (mut game, cage) = game();
    let hidden = exile(&mut game, cage, A, true);
    let gone = exile(&mut game, cage, A, true);
    let by = Linked { object: cage, text: game.state.obj(cage).card, acquired: Acquired::OWN };
    let library = ops::move_to(&mut cx(&mut game), gone, Zone::library(A));
    let (before, mark) = (game.state.clone(), game.state.mark());
    ops::turn_exiled_face_up(&mut cx(&mut game), &[hidden, gone, library]);
    assert!(!game.state.obj(hidden).face_down);
    assert!(game.state.obj(hidden).zone.is(ZoneKind::Exile));
    assert!(cantrip_api::Query::exiled_with(&cx(&mut game), by).contains(&hidden));
    assert!(before.obj(library) == game.state.obj(library));
    game.state.rollback(mark);
    assert!(game.state == before);
}

/// "Cards exiled face down can't be examined by any player except when instructions allow it" (CR 406.3): not by the owner of
/// one that was in their hand, nor by those who saw one on the battlefield or in a graveyard.
#[test]
fn no_player_may_look_at_a_card_exiled_face_down_wherever_it_was() {
    for zone in [Zone::hand(A), Zone::BATTLEFIELD, Zone::graveyard(A), Zone::library(A)] {
        let (mut game, _) = game();
        let card = put(&mut game, &CAGE, A, zone);
        let exiled = ops::exile_face_down(&mut cx(&mut game), &[card], None)[0];
        assert!(game.state.obj(exiled).face_down);
        assert!(seers(&game, exiled).is_empty(), "{zone:?}");
        ops::look_at(&mut cx(&mut game), B, &[exiled]);
        assert_eq!(seers(&game, exiled), [B], "{zone:?}");
    }
}

/// "That card's owner may look at that card as long as it remains in exile" (CR 702.143a, 702.143d): the owner alone, whoever's
/// ability foretold it, and nobody through a permission that is no foretelling. It is no look recorded in the game's log.
#[test]
fn a_foretold_card_is_its_owners_to_look_at() {
    let (mut game, _) = game();
    let foretold = put(&mut game, &CAGE, B, Zone::BATTLEFIELD);
    let foretold = ops::exile_face_down(&mut cx(&mut game), &[foretold], None)[0];
    cantrip_api::Game::allow_play(&mut cx(&mut game), foretold, B, PlayGrant { foretell: Foretell::ManaCostLess(2), later_turns: true, ..PlayGrant::CAST });
    assert_eq!(seers(&game, foretold), [B]);
    let other = put(&mut game, &CAGE, B, Zone::hand(B));
    let other = ops::exile_face_down(&mut cx(&mut game), &[other], None)[0];
    cantrip_api::Game::allow_play(&mut cx(&mut game), other, B, PlayGrant::CAST);
    assert!(seers(&game, other).is_empty());
    assert_eq!(looks(&game), 0);
}
