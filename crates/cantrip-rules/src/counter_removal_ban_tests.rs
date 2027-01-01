//! "[Counters] can't be removed from permanents your opponents control" (CR 101.2, 122.1; `CardDef::counter_removal_bans`: Fear of
//! Sleep Paralysis), over a test card: no effect takes such a counter off or moves it (CR 122.5), no cost is paid with it (CR
//! 118.3), and a permanent whose stun counter must stay doesn't become untapped (CR 122.1d).

use crate::{Cx, Game, Setup, counters, ops};
use cantrip_api::*;

const YOU: PlayerId = PlayerId(0);
const OPPONENT: PlayerId = PlayerId(1);

static BEAR: CardDef = CardDef { name: "Removal Ban Test Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

fn stun_stays_on_opponents(q: &dyn Query, asker: &Asker, _: ObjectId, controller: PlayerId, kind: CounterKind) -> bool {
    kind == CounterKind::Stun && q.state().opponents(asker.controller).any(|p| p == controller)
}
static BAN: CardDef =
    CardDef { name: "Removal Ban Test Ban", types: TypeSet::of(&[CardType::Enchantment]), counter_removal_bans: &[stun_stays_on_opponents], ..CardDef::BLANK };

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&BEAR, &BAN])));
    Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() })
}

fn put(g: &mut Game, def: &'static CardDef, player: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), player, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// Your ban, an opponent's Bear and your own, each tapped with a stun counter and a +1/+1 counter.
fn stunned() -> (Game, ObjectId, ObjectId, ObjectId) {
    let mut g = game();
    let ban = put(&mut g, &BAN, YOU);
    let [theirs, yours] = [OPPONENT, YOU].map(|player| {
        let id = put(&mut g, &BEAR, player);
        g.state.update_obj(id, |o| o.tapped = true);
        counters::put(&mut cx(&mut g), id, CounterKind::Stun, 1, YOU, counters::How::Effect);
        counters::put(&mut cx(&mut g), id, CounterKind::PlusOne, 1, YOU, counters::How::Effect);
        id
    });
    (g, ban, theirs, yours)
}

fn counts(g: &Game, id: ObjectId) -> (i32, i32) {
    (g.state.obj(id).counters(CounterKind::Stun), g.state.obj(id).counters(CounterKind::PlusOne))
}

/// The counter stays on whatever takes it off, those of another kind and those on another's permanent do not; the ban ends with
/// the permanent that has it.
#[test]
fn a_banned_removal_leaves_that_kind_on_those_permanents_only() {
    let (mut g, ban, theirs, yours) = stunned();
    for id in [theirs, yours] {
        counters::remove(&mut cx(&mut g), id, CounterKind::Stun, 1);
        counters::remove(&mut cx(&mut g), id, CounterKind::PlusOne, 1);
    }
    assert_eq!((counts(&g, theirs), counts(&g, yours)), ((1, 0), (0, 0)));
    ops::move_to(&mut cx(&mut g), ban, Zone::graveyard(YOU));
    counters::remove(&mut cx(&mut g), theirs, CounterKind::Stun, 1);
    assert_eq!(counts(&g, theirs), (0, 0));
}

/// CR 122.5: a move whose removal can't happen puts nothing on either; the other kind moves.
#[test]
fn a_banned_counter_is_not_moved() {
    let (mut g, _, theirs, yours) = stunned();
    let moves = [(theirs, yours, CounterKind::Stun, 1), (theirs, yours, CounterKind::PlusOne, 1)];
    let moved = cx(&mut g).acting_as(YOU, |cx| counters::move_among(cx, &moves));
    assert_eq!((moved, counts(&g, theirs), counts(&g, yours)), (1, (1, 0), (1, 2)));
}

/// Only the counters that may come off are offered (CR 608.2d): the +1/+1 counter is the lone kind to choose for a cost or an effect, and with
/// it gone nothing is asked.
#[test]
fn a_choice_of_counters_offers_none_that_must_stay() {
    let (mut g, _, theirs, _) = stunned();
    assert_eq!(cantrip_api::Game::choose_counter_kind_to_pay(&mut cx(&mut g), YOU, theirs, theirs), Ok(Some(CounterKind::PlusOne)));
    assert_eq!(cantrip_api::Game::choose_counter_kind_to_remove(&mut cx(&mut g), YOU, theirs, theirs, None), Ok(Some(CounterKind::PlusOne)));
    assert!(!cantrip_api::Game::can_remove_counters(&cx(&mut g), theirs, CounterKind::Stun));
    counters::remove(&mut cx(&mut g), theirs, CounterKind::PlusOne, 1);
    assert_eq!(counters::remove_up_to(&mut cx(&mut g), YOU, theirs, theirs, 3), Ok(0));
    assert_eq!(counts(&g, theirs), (1, 0));
}

/// CR 122.1d, 118.3: the untap would remove the counter instead, which can't be done, so the permanent stays tapped with its
/// counter, and untapping it pays no cost. Yours loses the counter, and untaps the next time.
#[test]
fn a_permanent_whose_stun_counter_stays_neither_untaps_nor_pays_with_it() {
    let (mut g, ban, theirs, yours) = stunned();
    assert!(!g.can_untap(theirs));
    assert!(g.can_untap(yours));
    for id in [theirs, yours] {
        ops::untap(&mut cx(&mut g), id);
        assert!(g.state.obj(id).tapped);
    }
    assert_eq!((counts(&g, theirs).0, counts(&g, yours).0), (1, 0));
    ops::untap(&mut cx(&mut g), yours);
    assert!(!g.state.obj(yours).tapped);
    ops::move_to(&mut cx(&mut g), ban, Zone::graveyard(YOU));
    assert!(g.can_untap(theirs));
}
