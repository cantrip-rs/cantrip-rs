//! An ability's triggering is an event of its own (`Event::AbilityTriggered`) that records what caused it (`TriggerCause`, CR 603.2):
//! asked of the abilities that listen for it as it triggers, over test cards. An ability that triggers on it is put on the stack above
//! the one it is about (CR 603.3b) and names that ability; the cause tells it which event the ability triggered from, so it may count
//! the abilities one kind of event caused and not those its own kind did.

use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);

fn life_changes(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    if matches!(event, Event::LifeChange { .. }) { Fired::PLAIN } else { None }
}

/// "Whenever an ability this creature controls triggers from a life total changing, ..." about that ability.
fn caused_by_a_life_total_changing(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::AbilityTriggered { source, serial, cause, .. } = *event else { return None };
    if cause.kind != EventMask::LIFE_CHANGE.bit() || q.controller(source) != me.controller {
        return None;
    }
    Fired::about(Target::Ability(serial))
}

/// A creature with an ability that triggers on a life total changing and one that triggers on the first triggering.
static WATCHER: CardDef = CardDef {
    name: "Ability Triggered Test Watcher",
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    abilities: &[
        triggered(when(EventMask::LIFE_CHANGE, life_changes), |_, _| Ok(()), "Whenever a life total changes, nothing."),
        triggered(when_asked(EventMask::ABILITY_TRIGGERED, caused_by_a_life_total_changing), |_, _| Ok(()), "Whenever an ability this player controls triggers from a life total changing, nothing."),
    ],
    ..CardDef::BLANK
};

/// A creature with only the first.
static BEAR: CardDef = CardDef { name: "Ability Triggered Test Bear", abilities: &[WATCHER.abilities[0]], ..WATCHER };

/// The watcher's second ability, and a first that targets an artifact: with none on the battlefield it is removed as it is put
/// on the stack (CR 603.3d).
static AIMLESS: CardDef = CardDef {
    name: "Ability Triggered Test Aimless",
    abilities: &[
        triggered(when(EventMask::LIFE_CHANGE, life_changes), |_, _| Ok(()), "Whenever a life total changes, nothing happens to target artifact.")
            .targets(&[cantrip_mechanics::targets::ARTIFACT]),
        WATCHER.abilities[1],
    ],
    ..WATCHER
};

static FILLER: CardDef = CardDef { name: "Ability Triggered Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

fn game(cards: &[&'static CardDef]) -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new(cards.iter().copied().chain([&FILLER]))));
    let deck = || vec![table.id_of(&FILLER); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
    while !g.state.agenda.is_empty() {
        g.state.frame_remove(0);
    }
    g.state.update_turn(|t| {
        t.number = 3;
        t.active = YOU;
        t.priority = YOU;
        t.set_step(Step::PrecombatMain);
    });
    g.state.frame_push(Frame::new(FrameKind::Priority));
    g
}

fn enter(game: &mut Game, def: &'static CardDef) -> ObjectId {
    let id = game.state.push_obj(Obj::new(game.cards.id_of(def), YOU, Zone::BATTLEFIELD));
    game.state.zone_push(Zone::BATTLEFIELD, id);
    id
}

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// CR 603.2, 603.3b: the watcher's first ability triggers on a life total changing; that is an event, which its second ability is asked
/// of, and it is put on the stack above the first and is about it, once: it was not caused by a life total changing, so the second
/// ability's own triggering is not counted again (it would never end).
#[test]
fn an_ability_triggering_on_an_ability_triggering_is_about_that_trigger_and_above_it() {
    let mut game = game(&[&WATCHER]);
    let watcher = enter(&mut game, &WATCHER);
    cx(&mut game).emit(Event::LifeChange { player: YOU, delta: -1, paid: 0 });
    game.run();
    let stack = &game.state.stack;
    assert_eq!(stack.len(), 2, "the first ability, and the second above it, and nothing more");
    assert!(stack.iter().all(|i| i.object == watcher && i.kind == StackKind::Triggered));
    assert_eq!(stack[1].subject, Target::Ability(stack[0].serial), "the second is about the first");
    assert_ne!(stack[0].ability, stack[1].ability);
}

/// CR 603.3d: an ability with no legal target for it is removed from the stack as it is put there, but it triggered all the
/// same: the watcher's ability triggers on it, and what it names was never on the stack (`GameState::ability_item`).
#[test]
fn an_ability_removed_for_want_of_a_target_still_triggered() {
    let mut game = game(&[&AIMLESS]);
    let aimless = enter(&mut game, &AIMLESS);
    cx(&mut game).emit(Event::LifeChange { player: YOU, delta: -1, paid: 0 });
    game.run();
    let stack = &game.state.stack;
    assert_eq!(stack.len(), 1, "the targeting ability was removed; the watcher's is on the stack");
    assert_eq!((stack[0].object, stack[0].ability.index), (aimless, 1));
    let Target::Ability(serial) = stack[0].subject else { panic!("it is about the ability") };
    assert!(game.state.ability_item(serial).is_none());
}

fn recorded(game: &Game) -> usize {
    game.log.iter().filter(|r| matches!(r.event, Event::AbilityTriggered { .. })).count()
}

/// The event is emitted and recorded only while an ability in the game could trigger on it (`layers::listened`),
/// whatever the card table holds: with the watcher in the table and nothing that listens in the game, the bear's ability triggers and
/// nothing is recorded; with the watcher on the battlefield, each of its abilities' triggering is.
#[test]
fn it_is_recorded_only_while_an_object_in_the_game_listens() {
    let mut quiet = game(&[&WATCHER, &BEAR]);
    assert!(quiet.cards.ability_triggered.any, "the table holds a listener");
    enter(&mut quiet, &BEAR);
    cx(&mut quiet).emit(Event::LifeChange { player: YOU, delta: -1, paid: 0 });
    quiet.run();
    assert_eq!(quiet.state.stack.len(), 1);
    assert_eq!(recorded(&quiet), 0, "no object in the game listens: nothing is recorded");

    let mut loud = game(&[&WATCHER, &BEAR]);
    enter(&mut loud, &WATCHER);
    cx(&mut loud).emit(Event::LifeChange { player: YOU, delta: -1, paid: 0 });
    loud.run();
    assert_eq!(loud.state.stack.len(), 2, "the watcher's first, and its second about it");
    assert_eq!(recorded(&loud), 2, "each triggering is recorded while the watcher is on the battlefield");
}

/// A phased-out permanent is treated as though it does not exist (CR 702.26b): a phased-out watcher listens for nothing.
#[test]
fn a_phased_out_listener_listens_for_nothing() {
    let mut game = game(&[&WATCHER, &BEAR]);
    enter(&mut game, &BEAR);
    let watcher = game.state.push_obj(Obj::new(game.cards.id_of(&WATCHER), YOU, Zone::PHASED_OUT));
    game.state.zone_push(Zone::PHASED_OUT, watcher);
    cx(&mut game).emit(Event::LifeChange { player: YOU, delta: -1, paid: 0 });
    game.run();
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(recorded(&game), 0);
}

/// An ability an effect gave an object listens as a printed one does (CR 613.1f): the bear given the watcher's second ability.
#[test]
fn a_given_listener_listens() {
    let mut game = game(&[&WATCHER, &BEAR]);
    let bear = enter(&mut game, &BEAR);
    let given = AbilityRef { card: game.cards.id_of(&WATCHER), index: 1 };
    cantrip_api::Game::add_effect(&mut cx(&mut game), bear, bear, EffectKind::AddAbility(given), Duration::Indefinite);
    cx(&mut game).emit(Event::LifeChange { player: YOU, delta: -1, paid: 0 });
    game.run();
    let stack = &game.state.stack;
    assert_eq!(stack.len(), 2, "the bear's first, and the given one above it about it");
    assert_eq!(stack[1].subject, Target::Ability(stack[0].serial));
    assert_eq!(recorded(&game), 2);
}

/// "When this creature enters or dies, nothing." and an ability that listens for triggers, so that each is recorded.
static HERALD: CardDef = CardDef {
    name: "Ability Triggered Test Herald",
    abilities: &[
        triggered(cantrip_mechanics::triggers::THIS_ENTERS, |_, _| Ok(()), "When this creature enters, nothing."),
        triggered(cantrip_mechanics::triggers::THIS_DIES, |_, _| Ok(()), "When this creature dies, nothing."),
    ],
    ..WATCHER
};

/// What caused the first ability to trigger once `happens` has, with a watcher and a herald on the battlefield: the kind of the
/// event, whether it was about the ability's own source, and whether that entered the battlefield.
fn cause_of(happens: impl Fn(&mut Game, ObjectId)) -> (u8, bool, EnteringCause) {
    let mut game = game(&[&WATCHER, &HERALD]);
    enter(&mut game, &WATCHER);
    let herald = enter(&mut game, &HERALD);
    happens(&mut game, herald);
    game.run();
    let first = game.log.iter().find_map(|r| if let Event::AbilityTriggered { cause, .. } = r.event { Some(cause) } else { None });
    first.map(|cause| (cause.kind, cause.about_source, cause.entering)).expect("an ability triggered")
}

/// The cause tells a permanent's entering the battlefield (CR 603.6a) from its leaving it (CR 603.6c), which are one kind of event and
/// both about the ability's own source, and tells neither of a life total changing.
#[test]
fn the_cause_tells_entering_from_dying() {
    let (zone, life) = (EventMask::ZONE_CHANGE.bit(), EventMask::LIFE_CHANGE.bit());
    let entered = cause_of(|game, _| {
        let card = game.state.push_obj(Obj::new(game.cards.id_of(&HERALD), YOU, Zone::hand(YOU)));
        game.state.zone_push(Zone::hand(YOU), card);
        assert!(cantrip_api::Game::put_onto_battlefield(&mut cx(game), card, YOU, false).is_ok(), "nothing is asked");
    });
    assert_eq!(entered, (zone, true, EnteringCause::Source));
    assert_eq!(cause_of(|game, herald| { cantrip_api::Game::destroy(&mut cx(game), herald); }), (zone, true, EnteringCause::No));
    assert_eq!(cause_of(|game, _| crate::ops::change_life(&mut cx(game), YOU, -1)), (life, false, EnteringCause::No));
}

/// CR 603.2, 603.3a: an ability triggers as its event happens. The watcher that leaves the battlefield before the abilities that wait
/// are put on the stack has triggered, and one that arrives only then has not.
#[test]
fn what_listens_is_asked_as_the_ability_triggers() {
    let mut left = game(&[&WATCHER]);
    let watcher = enter(&mut left, &WATCHER);
    cx(&mut left).emit(Event::LifeChange { player: YOU, delta: -1, paid: 0 });
    assert_eq!(left.state.stack.len(), 0, "they wait");
    cantrip_api::Game::destroy(&mut cx(&mut left), watcher);
    left.run();
    assert_eq!(left.state.stack.iter().map(|i| i.ability.index).collect::<Vec<_>>(), [0, 1], "both its abilities");

    let mut late = game(&[&WATCHER, &BEAR]);
    enter(&mut late, &BEAR);
    cx(&mut late).emit(Event::LifeChange { player: YOU, delta: -1, paid: 0 });
    enter(&mut late, &WATCHER);
    late.run();
    assert_eq!(late.state.stack.len(), 1, "the bear's alone");
}

fn enters_or_leaves(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    if matches!(event, Event::ZoneChange { .. }) { Fired::PLAIN } else { None }
}

/// "Whenever one or more creatures enter or die, nothing."
static USHER: CardDef = CardDef {
    name: "Ability Triggered Test Usher",
    abilities: &[triggered(when(EventMask::ZONE_CHANGE, enters_or_leaves), |_, _| Ok(()), "Whenever one or more creatures enter or die, nothing.").once_per_batch()],
    ..WATCHER
};

/// CR 603.2c: an ability that triggers once for several events of one time has each of them for its cause, so a permanent's entering is
/// one whichever of them is looked at first.
#[test]
fn an_entering_among_the_events_of_one_trigger_is_its_cause() {
    for entering_first in [true, false] {
        let mut game = game(&[&WATCHER, &USHER, &BEAR]);
        enter(&mut game, &WATCHER);
        let bear = enter(&mut game, &BEAR);
        let card = game.state.push_obj(Obj::new(game.cards.id_of(&BEAR), YOU, Zone::hand(YOU)));
        game.state.zone_push(Zone::hand(YOU), card);
        cantrip_api::Game::destroy(&mut cx(&mut game), bear);
        assert!(cantrip_api::Game::put_onto_battlefield(&mut cx(&mut game), card, YOU, false).is_ok(), "nothing is asked");
        let mut events: Vec<Event> = game.log.iter().map(|r| r.event).filter(|e| matches!(e, Event::ZoneChange { .. })).collect();
        assert_eq!(events.len(), 2);
        if entering_first {
            events.reverse();
        }
        enter(&mut game, &USHER);
        let start = game.log.len();
        cx(&mut game).emit_batch(&events, None);
        let causes: Vec<_> = game.log[start..].iter().filter_map(|r| if let Event::AbilityTriggered { cause, .. } = r.event { Some(cause.entering) } else { None }).collect();
        assert_eq!(causes, [EnteringCause::Another]);
    }
}

/// CR 608.2h, 707.10: an ability that leaves the stack while another there is about it is kept as it last was; one nothing names isn't.
#[test]
fn an_ability_another_is_about_is_kept_as_it_leaves_the_stack() {
    let mut game = game(&[&WATCHER]);
    enter(&mut game, &WATCHER);
    cx(&mut game).emit(Event::LifeChange { player: YOU, delta: -1, paid: 0 });
    game.run();
    let (first, second) = (game.state.stack[0], game.state.stack[1]);
    game.state.stack_remove(0);
    assert_eq!(game.state.ability_item(first.serial), Some(&first));
    game.state.stack_remove(0);
    assert!(game.state.ability_item(second.serial).is_none());
}
