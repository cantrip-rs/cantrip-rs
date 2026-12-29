//! "Whenever a land's ability causes you to add one or more mana of [a type]" (CR 106.4, 605.1b): the mana a resolved ability
//! has a player add is recorded once it has resolved (`Event::ManaAdded`), whether it is a mana ability, a triggered mana
//! ability or one that used the stack, and what that triggers is a triggered mana ability, resolved at once (CR 605.4a). It is
//! recorded only while something could trigger on it. Over test cards.

use crate::{Cx, Game, Setup};
use cantrip_api::*;
use cantrip_state::{Frame, FrameKind};

const YOU: PlayerId = PlayerId(0);
const THEM: PlayerId = PlayerId(1);

/// "Whenever a land's ability causes you to add one or more {G}", for `q`'s asker.
fn a_land_has_you_add_g(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ManaAdded { source, player, produced }
            if *player == me.controller && produced.get(Mana::G) > 0 && q.chars(*source).is(CardType::Land) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

fn one_more_g(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::G, 1);
    Ok(())
}

fn first_target_adds_two_g(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(Target::Player(player)) = g.state().targets(item).first().copied() {
        g.add_mana(player, Mana::G, 2);
    }
    Ok(())
}

static SUN: CardDef = CardDef {
    name: "Mana Added Sun",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(
        when_asked(EventMask::MANA_ADDED, a_land_has_you_add_g),
        one_more_g,
        "Whenever a land's ability causes you to add one or more {G}, add an additional {G}.",
    )
    .mana_ability(TriggeredMana::One(Mana::G))],
    ..CardDef::BLANK
};

static GROVE: CardDef = CardDef {
    name: "Mana Added Grove",
    has_cost: false,
    types: TypeSet::of(&[CardType::Land]),
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}."), mana_ability(TAP, add(Mana::R), "{T}: Add {R}.")],
    ..CardDef::BLANK
};

static ROCK: CardDef = CardDef {
    name: "Mana Added Rock",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    ..CardDef::BLANK
};

/// "{T}: Target player adds {G}{G}." It has a target, so it is no mana ability (CR 605.1a).
static SPRING: CardDef = CardDef {
    name: "Mana Added Spring",
    has_cost: false,
    types: TypeSet::of(&[CardType::Land]),
    abilities: &[ability(TAP, first_target_adds_two_g, "{T}: Target player adds {G}{G}.").targets(&[cantrip_mechanics::targets::PLAYER])],
    ..CardDef::BLANK
};

fn game() -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&SUN, &GROVE, &ROCK, &SPRING])));
    let deck = || vec![table.id_of(&GROVE); 20];
    let mut g = Game::new(table, &Setup { decks: vec![deck(), deck()], ..Default::default() });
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

fn cx(game: &mut Game) -> Cx<'_> {
    Cx { g: game, frame: usize::MAX, cursor: 0, mana_source: None, entering: None, lineage: Vec::new(), damage: None, asked_at: None, doer: None, producing: None, reached: None }
}

/// Activates the `nth` offered ability of `source` from priority.
fn activate(g: &mut Game, source: ObjectId, nth: usize) {
    activate_at(g, source, nth, Vec::new());
}

fn activate_at(g: &mut Game, source: ObjectId, nth: usize, targets: Vec<Target>) {
    g.run();
    let r = g.pending().cloned().expect("a question");
    let RequestKind::Priority { options } = &r.kind else { panic!("priority, not {:?}", r.kind) };
    let option = options.iter().filter(|o| o.source == Some(source)).nth(nth).cloned().expect("its ability is offered");
    g.answer(r.id, r.player, Answer::Act(Action { targets, ..Action::of(&option) })).expect("a legal answer");
    g.run();
}

fn held(g: &Game, player: PlayerId, mana: Mana) -> u32 {
    g.state.player(player).pool.get(mana)
}

/// The mana recorded as added: by what, for whom, how much of it green.
fn recorded(g: &Game) -> Vec<(ObjectId, PlayerId, u32)> {
    g.log
        .iter()
        .filter_map(|r| match r.event {
            Event::ManaAdded { source, player, produced } => Some((source, player, produced.get(Mana::G))),
            _ => None,
        })
        .collect()
}

/// A land's mana ability triggers it once, and the advice of what can be paid counts it; its own mana, an artifact's here, and
/// another type of the land's trigger nothing.
#[test]
fn a_lands_mana_ability_triggers_it_and_what_it_adds_does_not() {
    let mut g = game();
    let sun = put(&mut g, &SUN, YOU);
    let grove = put(&mut g, &GROVE, YOU);
    assert_eq!(crate::mana::available::available(&cx(&mut g), YOU).most_unrestricted(), 2);
    activate(&mut g, grove, 0);
    assert_eq!(held(&g, YOU, Mana::G), 2);
    assert!(g.state.stack.is_empty() && g.state.triggers.is_empty(), "it doesn't use the stack");
    assert_eq!(recorded(&g), [(grove, YOU, 1), (sun, YOU, 1)]);

    let mut g = game();
    put(&mut g, &SUN, YOU);
    let grove = put(&mut g, &GROVE, YOU);
    activate(&mut g, grove, 1);
    assert_eq!((held(&g, YOU, Mana::R), held(&g, YOU, Mana::G)), (1, 0));
}

/// Two of them each trigger on the land's mana, not on each other's.
#[test]
fn two_of_them_each_add_one() {
    let mut g = game();
    put(&mut g, &SUN, YOU);
    put(&mut g, &SUN, YOU);
    let grove = put(&mut g, &GROVE, YOU);
    assert_eq!(crate::mana::available::available(&cx(&mut g), YOU).most_unrestricted(), 3);
    activate(&mut g, grove, 0);
    assert_eq!(held(&g, YOU, Mana::G), 3);
}

/// Mana an artifact's ability adds triggers nothing.
#[test]
fn an_artifacts_mana_does_not_trigger_it() {
    let mut g = game();
    put(&mut g, &SUN, YOU);
    let rock = put(&mut g, &ROCK, YOU);
    assert_eq!(crate::mana::available::available(&cx(&mut g), YOU).most_unrestricted(), 1);
    activate(&mut g, rock, 0);
    assert_eq!(held(&g, YOU, Mana::G), 1);
}

/// A land's ability that used the stack adds mana as it resolves: the trigger is a mana ability all the same (CR 605.1b), resolved
/// before anyone has priority, once for the two mana, and for the player who added it.
#[test]
fn mana_added_from_the_stack_triggers_it_at_once_for_whoever_added_it() {
    for (target, sun_of, green) in [(YOU, YOU, 3), (THEM, YOU, 2), (THEM, THEM, 3)] {
        let mut g = game();
        put(&mut g, &SUN, sun_of);
        let spring = put(&mut g, &SPRING, YOU);
        activate_at(&mut g, spring, 0, vec![Target::Player(target)]);
        assert_eq!(g.state.stack.len(), 1, "no mana ability");
        for _ in 0..2 {
            let r = g.pending().cloned().expect("priority");
            g.answer(r.id, r.player, Answer::Pass).expect("a pass");
            g.run();
        }
        assert_eq!(held(&g, target, Mana::G), green, "{target:?} adds it, {sun_of:?} has the Sun");
        assert!(g.state.stack.is_empty() && g.state.triggers.is_empty());
    }
}

/// With nothing that could trigger on it, no mana added is recorded.
#[test]
fn it_is_recorded_only_while_something_listens() {
    let mut g = game();
    let grove = put(&mut g, &GROVE, YOU);
    activate(&mut g, grove, 0);
    assert_eq!(held(&g, YOU, Mana::G), 1);
    assert_eq!(recorded(&g), []);
}
