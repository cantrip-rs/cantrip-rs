//! A connive (CR 701.50) is announced as `Event::Connived` once it has been carried out (CR 701.50f), naming the permanent
//! that connived and the controller it had (read as it last was where the permanent has left the battlefield, CR 701.50b),
//! once for a connive of any number and never for connive 0 (CR 701.50e). Test-only cards: creatures whose abilities
//! connive, connive 2 and connive 0, and one that sacrifices itself to connive.

use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

fn connives<const N: u32>(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    cantrip_mechanics::connive_n(g, item.object, item.object, N)
}

const fn conniver(name: &'static str, abilities: &'static [AbilityDef]) -> CardDef {
    CardDef { name, types: TypeSet::of(&[CardType::Creature]), power: Some(1), toughness: Some(1), abilities, ..CardDef::BLANK }
}
static ONE: CardDef = conniver("Connive Event One", &[ability(Cost::NONE, connives::<1>, "This creature connives.")]);
static TWO: CardDef = conniver("Connive Event Two", &[ability(Cost::NONE, connives::<2>, "This creature connives 2.")]);
static NONE: CardDef = conniver("Connive Event None", &[ability(Cost::NONE, connives::<0>, "This creature connives 0.")]);
static MARTYR: CardDef = conniver("Connive Event Martyr", &[ability(SACRIFICE_THIS, connives::<1>, "Sacrifice this creature: It connives.")]);
static SPELL: CardDef = CardDef { name: "Connive Event Spell", types: TypeSet::of(&[CardType::Sorcery]), ..CardDef::BLANK };
static LAND: CardDef = CardDef { name: "Connive Event Land", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// A game at your first main phase, each hand empty and each library twenty of `card`.
fn game(card: &'static CardDef) -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&ONE, &TWO, &NONE, &MARTYR, &SPELL, &LAND])));
    let card = table.id_of(card);
    let mut g = Game::new(table, &Setup { decks: vec![vec![card; 20], vec![card; 20]], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g.state.update_player(YOU, |p| p.turn_began = 1);
    for player in [YOU, THEM] {
        while let Some(&card) = g.state.zone(Zone::hand(player)).first() {
            g.state.zone_remove(Zone::hand(player), card);
        }
    }
    g
}

/// Puts `def` onto the battlefield, owned and controlled by you.
fn put(g: &mut Game, def: &'static CardDef) -> ObjectId {
    let mut obj = Obj::new(g.cards.id_of(def), YOU, Zone::BATTLEFIELD);
    obj.timestamp = g.state.timestamp();
    let id = g.state.push_obj(obj);
    g.state.zone_push(Zone::BATTLEFIELD, id);
    id
}

/// Activates `source`'s ability and plays the stack out, discarding all it drew (the hand was empty); the events recorded meanwhile.
fn connive_with(g: &mut Game, source: ObjectId) -> Vec<Event> {
    let start = g.log.len();
    g.run();
    let r = g.pending().cloned().expect("a question");
    let RequestKind::Priority { options } = &r.kind else { panic!("unexpected {:?}", r.kind) };
    let option = options.iter().find(|o| o.kind == ActionKind::ActivateAbility && o.source == Some(source)).expect("the ability is offered");
    g.answer(r.id, r.player, Answer::Act(Action::of(option))).unwrap();
    for _ in 0..20 {
        g.run();
        let r = g.pending().cloned().expect("a question");
        let answer = match &r.kind {
            RequestKind::Priority { .. } if g.state.stack.is_empty() => break,
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::ChooseCards { purpose: Purpose::Discard, cards, .. } => Answer::Cards(cards.clone()),
            other => panic!("unexpected {other:?}"),
        };
        g.answer(r.id, r.player, answer).unwrap();
    }
    g.log[start..].iter().map(|r| r.event).collect()
}

fn connived(events: &[Event]) -> Vec<(ObjectId, PlayerId)> {
    events.iter().filter_map(|e| if let Event::Connived { permanent, player } = *e { Some((permanent, player)) } else { None }).collect()
}

fn at(events: &[Event], which: impl Fn(&Event) -> bool) -> usize {
    events.iter().position(which).unwrap_or_else(|| panic!("no such event: {events:?}"))
}

#[test]
fn a_connive_is_announced_once_it_has_been_carried_out() {
    let mut g = game(&SPELL);
    let creature = put(&mut g, &ONE);
    let events = connive_with(&mut g, creature);
    assert_eq!(connived(&events), vec![(creature, YOU)], "{events:?}");
    assert_eq!(g.state.obj(creature).counters(CounterKind::PlusOne), 1);
    // CR 701.50f: it connives after the process is complete - the draw, the discard and the counter.
    let connive = at(&events, |e| matches!(e, Event::Connived { .. }));
    assert!(at(&events, |e| matches!(e, Event::Drew { .. })) < connive, "{events:?}");
    assert!(at(&events, |e| matches!(e, Event::CountersPut { .. })) < connive, "{events:?}");
}

#[test]
fn a_connive_that_discards_a_land_card_is_announced_without_a_counter() {
    let mut g = game(&LAND);
    let creature = put(&mut g, &ONE);
    let events = connive_with(&mut g, creature);
    assert_eq!(connived(&events), vec![(creature, YOU)], "{events:?}");
    assert_eq!(g.state.obj(creature).counters(CounterKind::PlusOne), 0);
}

#[test]
fn a_connive_that_can_do_nothing_is_announced_all_the_same() {
    let mut g = game(&SPELL);
    while let Some(&card) = g.state.zone(Zone::library(YOU)).first() {
        g.state.zone_remove(Zone::library(YOU), card);
    }
    let creature = put(&mut g, &ONE);
    let start = g.log.len();
    // Straight through the mechanic: the player who couldn't draw loses as soon as state-based actions are checked (CR 704.5b).
    let mut cx = Cx { g: &mut g, frame: 0, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None };
    cantrip_mechanics::connive(&mut cx, creature, creature).unwrap();
    let events: Vec<Event> = g.log[start..].iter().map(|r| r.event).collect();
    assert_eq!(connived(&events), vec![(creature, YOU)], "{events:?}");
    assert!(!events.iter().any(|e| matches!(e, Event::Drew { .. } | Event::Discarded { .. } | Event::CountersPut { .. })), "{events:?}");
}

#[test]
fn a_creature_that_left_the_battlefield_still_connived_as_its_controller_had_it() {
    let mut g = game(&SPELL);
    let creature = put(&mut g, &MARTYR);
    // You control a creature its owner, the opponent, gets back as it leaves (CR 701.50b).
    g.state.update_obj(creature, |o| o.owner = THEM);
    let events = connive_with(&mut g, creature);
    assert!(!g.state.battlefield().contains(&creature), "it was sacrificed");
    assert_eq!(connived(&events), vec![(creature, YOU)], "{events:?}");
}

#[test]
fn connive_two_is_announced_once_and_connive_zero_never() {
    let mut g = game(&SPELL);
    let two = put(&mut g, &TWO);
    let events = connive_with(&mut g, two);
    assert_eq!(connived(&events), vec![(two, YOU)], "{events:?}");
    assert_eq!(g.state.obj(two).counters(CounterKind::PlusOne), 2);

    let mut g = game(&SPELL);
    let none = put(&mut g, &NONE);
    let events = connive_with(&mut g, none);
    // CR 701.50e: a permanent that would connive 0 does not connive.
    assert_eq!(connived(&events), vec![], "{events:?}");
}
