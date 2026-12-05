//! A trigger on each counter (CR 603.2c: "An ability triggers only once each time its trigger event occurs. However, it can
//! trigger repeatedly if one event contains multiple occurrences"; `Trigger::each_counter`): "whenever a +1/+1 counter is put
//! on this creature" triggers once for each counter of a placement that puts several at once, and for each it enters with
//! (CR 122.6; the rulings of Fathom Mage and Bloodcrazed Hoplite), each triggering its own object on the stack, its own
//! against "triggers only once each turn", and each made to trigger an additional time (CR 603.2d) on its own; "one or more
//! +1/+1 counters" stays once per event. Over test cards using the shared trigger conditions.

use crate::{Cx, Game, Setup, counters, ops};
use cantrip_api::*;
use cantrip_mechanics::triggers::{PLUS_ONE_COUNTER_PUT_ON_THIS, PLUS_ONE_COUNTERS_PUT_ON_THIS, TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE};
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn nothing(_: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    Ok(())
}

/// Fathom Mage's and Bloodcrazed Hoplite's trigger condition.
static MAGE: CardDef = CardDef {
    name: "Each Counter Mage",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[triggered(PLUS_ONE_COUNTER_PUT_ON_THIS, nothing, "Whenever a +1/+1 counter is put on this creature, do nothing.")],
    ..CardDef::BLANK
};

/// The same, limited: "This ability triggers only once each turn."
static LIMITED: CardDef = CardDef {
    name: "Each Counter Limited Mage",
    abilities: &[triggered(
        PLUS_ONE_COUNTER_PUT_ON_THIS,
        nothing,
        "Whenever a +1/+1 counter is put on this creature, do nothing. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    ..MAGE
};

/// Pensive Professor's "one or more" trigger condition.
static PROFESSOR: CardDef = CardDef {
    name: "Each Counter Professor",
    abilities: &[triggered(PLUS_ONE_COUNTERS_PUT_ON_THIS, nothing, "Whenever one or more +1/+1 counters are put on this creature, do nothing.")],
    ..MAGE
};

/// "If a counter being put on a permanent causes a triggered ability of a permanent you control to trigger, that ability
/// triggers an additional time."
fn counters_trigger_again(_: &dyn Query, asker: &Asker, event: &Event, triggering: &Triggering) -> bool {
    matches!(event, Event::CountersPut { .. }) && triggering.permanent && triggering.controller == asker.controller
}

static AGAIN: CardDef = CardDef {
    name: "Each Counter Again",
    types: TypeSet::of(&[CardType::Enchantment]),
    additional_triggers: &[counters_trigger_again],
    ..CardDef::BLANK
};

/// Aeon Chronicler's trigger condition, on a card with nothing else.
static CHRONICLER: CardDef = CardDef {
    name: "Each Counter Chronicler",
    abilities: &[triggered(
        TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE,
        nothing,
        "Whenever a time counter is removed from this card while it's exiled, do nothing.",
    )],
    ..MAGE
};

/// "If one or more counters would be put on a permanent, that many plus one of each of those kinds are put on it instead"
/// (Winding Constrictor's, Pir's; Hardened Scales' for +1/+1 counters).
fn any_permanent(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Counters(_))
}

fn plus_one(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Counters(c) = proposal {
        for n in c.counts.iter_mut().filter(|n| **n > 0) {
            *n += 1;
        }
    }
}

static PLUS_ONE: CardDef = CardDef {
    name: "Each Counter Plus One",
    types: TypeSet::of(&[CardType::Enchantment]),
    replacements: &[replacement(ReplacementKind::Counters, any_permanent, plus_one, "that many plus one of each kind")],
    ..CardDef::BLANK
};

/// A creature with nothing else, for counters to be moved from.
static BEAR: CardDef = CardDef { name: "Each Counter Bear", abilities: &[], ..MAGE };

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&MAGE, &LIMITED, &PROFESSOR, &AGAIN, &CHRONICLER, &PLUS_ONE, &BEAR])));
    let mut g = Game::new(table, &Setup { decks: vec![Vec::new(), Vec::new()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    for player in [YOU, THEM] {
        g.state.update_player(player, |p| p.drew_from_empty = false);
    }
    g.state.update_turn(|t| {
        t.number = 1;
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g
}

fn put(g: &mut Game, def: &'static CardDef, controller: PlayerId) -> ObjectId {
    let id = g.state.push_obj(Obj::new(g.cards.id_of(def), controller, Zone::BATTLEFIELD));
    let timestamp = g.state.timestamp();
    g.state.update_obj(id, |o| o.timestamp = timestamp);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    g.state.see_statics();
    id
}

fn cx(g: &mut Game) -> Cx<'_> {
    Cx { g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// `source`'s triggerings waiting to be put on the stack.
fn waiting(g: &Game, source: ObjectId) -> usize {
    g.state.triggers.iter().filter(|t| t.source == source).count()
}

fn clear(g: &mut Game) {
    g.state.triggers.clear();
}

/// Three +1/+1 counters put on it at once trigger it three times, each its own object on the stack: the controller is asked
/// to order them, as for any triggered abilities of theirs that trigger together (CR 603.3b).
#[test]
fn three_counters_at_once_are_three_triggers_on_the_stack() {
    let mut g = game();
    let mage = put(&mut g, &MAGE, YOU);
    counters::put(&mut cx(&mut g), mage, CounterKind::PlusOne, 3, YOU, counters::How::Effect);
    assert_eq!(waiting(&g, mage), 3);
    g.run();
    let order = g.pending().cloned().expect("the three triggerings are ordered");
    assert!(matches!(&order.kind, RequestKind::OrderTriggers { sources, .. } if *sources == vec![mage; 3]), "{:?}", order.kind);
    g.answer(order.id, YOU, Answer::Order(vec![0, 1, 2])).unwrap();
    g.run();
    assert_eq!(g.state.stack.iter().filter(|i| i.kind == StackKind::Triggered && i.object == mage).count(), 3);
    assert_eq!(waiting(&g, mage), 0);
}

/// One counter is one trigger; another kind of counter, -1/-1 counters among them, none.
#[test]
fn one_counter_is_one_trigger_and_other_kinds_none() {
    let mut g = game();
    let mage = put(&mut g, &MAGE, YOU);
    counters::put(&mut cx(&mut g), mage, CounterKind::PlusOne, 1, YOU, counters::How::Effect);
    assert_eq!(waiting(&g, mage), 1);
    clear(&mut g);
    counters::put(&mut cx(&mut g), mage, CounterKind::MinusOne, 2, THEM, counters::How::Effect);
    let mut counts = [0; CounterKind::COUNT];
    counts[CounterKind::Flying as usize] = 1;
    counts[CounterKind::Shield as usize] = 2;
    counters::put_all(&mut cx(&mut g), mage, counts, YOU, counters::How::Effect);
    assert_eq!(waiting(&g, mage), 0);
}

/// Counters put by an opponent trigger it too ("whenever a +1/+1 counter is put", by anyone): two of them, twice.
#[test]
fn counters_an_opponent_puts_trigger_it_for_each() {
    let mut g = game();
    let mage = put(&mut g, &MAGE, YOU);
    counters::put(&mut cx(&mut g), mage, CounterKind::PlusOne, 2, THEM, counters::How::Effect);
    assert_eq!(waiting(&g, mage), 2);
    assert!(g.state.triggers.iter().all(|t| t.controller == YOU));
}

/// A creature entering with two +1/+1 counters triggers it twice (CR 122.6; Fathom Mage's ruling).
#[test]
fn entering_with_two_counters_triggers_twice() {
    let mut g = game();
    let card = g.state.push_obj(Obj::new(g.cards.id_of(&MAGE), YOU, Zone::hand(YOU)));
    g.state.zone_push(Zone::hand(YOU), card);
    let new = ops::put_onto_battlefield_with(&mut cx(&mut g), &[(card, YOU, false)], ZoneReason::Other, &[(CounterKind::PlusOne, 2)]).unwrap()[0];
    assert_eq!(g.state.obj(new).counters(CounterKind::PlusOne), 2);
    assert_eq!(waiting(&g, new), 2);
}

/// "This ability triggers only once each turn": of three counters put at once, only the first triggers it, and nothing
/// more that turn.
#[test]
fn only_once_each_turn_takes_the_first_counter_alone() {
    let mut g = game();
    let mage = put(&mut g, &LIMITED, YOU);
    counters::put(&mut cx(&mut g), mage, CounterKind::PlusOne, 3, YOU, counters::How::Effect);
    assert_eq!(waiting(&g, mage), 1);
    clear(&mut g);
    counters::put(&mut cx(&mut g), mage, CounterKind::PlusOne, 1, YOU, counters::How::Effect);
    assert_eq!(waiting(&g, mage), 0);
}

/// An ability that triggers an additional time (CR 603.2d) does so for each counter: two counters with it are four triggers.
#[test]
fn an_additional_time_doubles_each_counters_trigger() {
    let mut g = game();
    put(&mut g, &AGAIN, YOU);
    let mage = put(&mut g, &MAGE, YOU);
    counters::put(&mut cx(&mut g), mage, CounterKind::PlusOne, 2, YOU, counters::How::Effect);
    assert_eq!(waiting(&g, mage), 4);
    // One or more counters: once, and once more.
    clear(&mut g);
    let professor = put(&mut g, &PROFESSOR, YOU);
    counters::put(&mut cx(&mut g), professor, CounterKind::PlusOne, 2, YOU, counters::How::Effect);
    assert_eq!(waiting(&g, professor), 2);
}

/// "One or more +1/+1 counters are put on this creature" is one trigger however many are put (CR 603.2c).
#[test]
fn one_or_more_is_still_once_per_event() {
    let mut g = game();
    let professor = put(&mut g, &PROFESSOR, YOU);
    counters::put(&mut cx(&mut g), professor, CounterKind::PlusOne, 3, YOU, counters::How::Effect);
    assert_eq!(waiting(&g, professor), 1);
}

/// It triggers once for each counter actually put, as many as the replacement effects of counters being put left (CR 614.1a,
/// 614.6): one +1/+1 counter put with "that many plus one" in play is two counters, so two triggers.
#[test]
fn a_replacement_that_adds_one_triggers_it_for_each_counter_put() {
    let mut g = game();
    put(&mut g, &PLUS_ONE, YOU);
    let mage = put(&mut g, &MAGE, YOU);
    counters::put(&mut cx(&mut g), mage, CounterKind::PlusOne, 1, YOU, counters::How::Effect);
    assert_eq!(g.state.obj(mage).counters(CounterKind::PlusOne), 2);
    assert_eq!(waiting(&g, mage), 2);
}

/// Counters moved onto it are counters put on it (CR 122.5): two +1/+1 counters moved from another creature trigger it twice.
#[test]
fn counters_moved_onto_it_trigger_it_for_each() {
    let mut g = game();
    let bear = put(&mut g, &BEAR, YOU);
    let mage = put(&mut g, &MAGE, YOU);
    counters::put(&mut cx(&mut g), bear, CounterKind::PlusOne, 3, YOU, counters::How::Effect);
    assert_eq!(waiting(&g, mage), 0);
    let moved = counters::mv(&mut Cx { doer: Some(YOU), ..cx(&mut g) }, bear, mage, CounterKind::PlusOne, 2);
    assert_eq!(moved, 2);
    assert_eq!(waiting(&g, mage), 2);
}

/// "Whenever a time counter is removed from this card while it's exiled": two removed at once trigger it twice; from the card
/// on the battlefield, where the ability doesn't function, none.
#[test]
fn time_counters_removed_in_exile_trigger_for_each() {
    let mut g = game();
    let card = g.state.push_obj(Obj::new(g.cards.id_of(&CHRONICLER), YOU, Zone::exile(YOU)));
    g.state.zone_push(Zone::exile(YOU), card);
    counters::put(&mut cx(&mut g), card, CounterKind::Time, 3, YOU, counters::How::Effect);
    assert_eq!(waiting(&g, card), 0, "counters put are not counters removed");
    counters::remove(&mut cx(&mut g), card, CounterKind::Time, 2);
    assert_eq!(waiting(&g, card), 2);
    clear(&mut g);
    let permanent = put(&mut g, &CHRONICLER, YOU);
    counters::put(&mut cx(&mut g), permanent, CounterKind::Time, 3, YOU, counters::How::Effect);
    counters::remove(&mut cx(&mut g), permanent, CounterKind::Time, 2);
    assert_eq!(waiting(&g, permanent), 0);
}
