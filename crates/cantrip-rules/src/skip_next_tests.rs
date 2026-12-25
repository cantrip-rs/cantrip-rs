//! "[Player] skips their next combat phase" and "skips their next untap step" (CR 500.11, 614.10): each effect skips one, the
//! next that would begin and is not skipped already (CR 614.10a), never one that has begun; and "an additional upkeep step after
//! this step" (CR 500.9), from which the turn goes on where it was. Over test cards.

use crate::{Game, Setup};
use cantrip_api::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

static FILLER: CardDef = CardDef { name: "Skip Next Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };
static BEAR: CardDef = CardDef { name: "Skip Next Test Bear", types: TypeSet::of(&[CardType::Creature]), power: Some(2), toughness: Some(2), ..CardDef::BLANK };

/// "At the beginning of `STEP` of turn `TURN`", the first such step of it.
fn begins<const TURN: u32, const STEP: u8>(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    let turn = q.state().turn;
    match event {
        Event::StepBegan { step } if *step as u8 == STEP && turn.number == TURN && turn.upkeep_added_after.is_none() => Fired::PLAIN,
        _ => None,
    }
}

fn the_second_player_skips_their_next_combat_phase(g: &mut dyn cantrip_api::Game, item: &StackItem) -> Result<(), Suspend> {
    g.skip_next(item, P1, SkippedPart::CombatPhase);
    Ok(())
}

fn additional_upkeep_steps<const N: u32>(g: &mut dyn cantrip_api::Game, _: &StackItem) -> Result<(), Suspend> {
    for _ in 0..N {
        g.add_upkeep_step();
    }
    Ok(())
}

static LATE_SKIP: CardDef = CardDef {
    name: "Skip Next Test Late Skip",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(when(EventMask::STEP_BEGAN, begins::<2, { Step::BeginCombat as u8 }>), the_second_player_skips_their_next_combat_phase, "Skip.")],
    ..CardDef::BLANK
};
static UPKEEPS: CardDef = CardDef {
    name: "Skip Next Test Upkeeps",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        triggered(when(EventMask::STEP_BEGAN, begins::<2, { Step::Upkeep as u8 }>), additional_upkeep_steps::<2>, "Two upkeep steps."),
        triggered(when(EventMask::STEP_BEGAN, begins::<3, { Step::Draw as u8 }>), additional_upkeep_steps::<1>, "One upkeep step."),
    ],
    ..CardDef::BLANK
};

/// Runs the game, passing and declaring nothing, until `stop` is true of the game as a question is asked.
fn until(g: &mut Game, stop: impl Fn(&Game) -> bool) {
    for _ in 0..600 {
        g.run();
        if stop(g) {
            return;
        }
        let request = g.pending().cloned().expect("a question");
        let answer = match &request.kind {
            RequestKind::Priority { .. } => Answer::Pass,
            RequestKind::DeclareAttackers { .. } => Answer::Attack(Vec::new()),
            RequestKind::DeclareBlockers { .. } => Answer::Block(Vec::new()),
            RequestKind::DiscardToHandSize { count, hand } => Answer::Cards(hand.iter().copied().take(*count as usize).collect()),
            other => panic!("unexpected question {other:?}"),
        };
        g.answer(request.id, request.player, answer).unwrap();
    }
    panic!("the game never came there");
}

/// Until the first question of `step` in turn `number`.
fn until_step(g: &mut Game, number: u32, step: Step) {
    until(g, |g| g.state.turn.number == number && g.state.turn.step() == step);
}

/// A game of two about to begin with P0's turn 1, `held` on the battlefield under P1's control.
fn game(held: &'static CardDef) -> (Game, ObjectId) {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &LATE_SKIP, &UPKEEPS])));
    let deck = vec![table.id_of(&FILLER); 40];
    let mut g = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    g.verify = true;
    let id = g.state.push_obj(Obj::new(table.id_of(held), P1, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, id);
    (g, id)
}

fn skip_next(g: &mut Game, player: PlayerId, part: SkippedPart) {
    let source = g.state.zone(Zone::BATTLEFIELD)[0];
    let timestamp = g.state.timestamp();
    let kind = EffectKind::SkipNext { player, part };
    g.state.effect_push(ContinuousEffect { source, controller: P0, timestamp, affected: source, kind, duration: Duration::Indefinite, words: Words::NONE });
}

/// The turns a step was begun in, by the event log.
fn turns_with(g: &Game, wanted: Step) -> Vec<u32> {
    g.log.iter().filter(|r| matches!(r.event, Event::StepBegan { step } if step == wanted)).map(|r| r.turn).collect()
}

/// The steps begun in a turn, by the event log.
fn steps_of(g: &Game, turn: u32) -> Vec<Step> {
    g.log.iter().filter(|r| r.turn == turn).filter_map(|r| if let Event::StepBegan { step } = r.event { Some(step) } else { None }).collect()
}

#[test]
fn two_skips_of_the_next_combat_phase_skip_two_of_that_player() {
    let (mut g, _) = game(&BEAR);
    skip_next(&mut g, P1, SkippedPart::CombatPhase);
    skip_next(&mut g, P1, SkippedPart::CombatPhase);
    until_step(&mut g, 6, Step::PostcombatMain);
    for step in [Step::BeginCombat, Step::EndOfCombat] {
        assert_eq!(turns_with(&g, step), vec![1, 3, 5, 6], "P1's turns 2 and 4 have no combat phase");
    }
    assert!(g.state.effects.is_empty(), "both are used up");
}

#[test]
fn a_combat_phase_that_has_begun_is_not_the_next_one() {
    let (mut g, _) = game(&LATE_SKIP);
    until_step(&mut g, 4, Step::PostcombatMain);
    assert_eq!(turns_with(&g, Step::EndOfCombat), vec![1, 2, 3]);
}

#[test]
fn a_skip_of_the_next_untap_step_skips_one_of_that_player() {
    let (mut g, bear) = game(&BEAR);
    skip_next(&mut g, P1, SkippedPart::UntapStep);
    g.state.update_obj(bear, |o| o.tapped = true);
    until_step(&mut g, 3, Step::PrecombatMain);
    assert!(g.state.obj(bear).tapped, "the untap step of turn 2 was skipped");
    assert!(g.state.effects.is_empty(), "and the skip is used up");
    until_step(&mut g, 4, Step::Upkeep);
    assert!(!g.state.obj(bear).tapped);
}

#[test]
fn additional_upkeep_steps_come_after_the_step_and_the_turn_goes_on_from_it() {
    let (mut g, _) = game(&UPKEEPS);
    until_step(&mut g, 2, Step::PostcombatMain);
    let steps = steps_of(&g, 2);
    let from = steps.iter().position(|&s| s == Step::Upkeep).unwrap();
    assert_eq!(steps[from..from + 5], [Step::Upkeep, Step::Upkeep, Step::Upkeep, Step::Draw, Step::PrecombatMain]);

    // Added in the draw step, it does not lead to a second draw step.
    until_step(&mut g, 4, Step::Upkeep);
    let steps = steps_of(&g, 3);
    let from = steps.iter().position(|&s| s == Step::Draw).unwrap();
    assert_eq!(steps[from..from + 3], [Step::Draw, Step::Upkeep, Step::PrecombatMain]);
    assert_eq!(turns_with(&g, Step::Upkeep), vec![1, 2, 2, 2, 3, 3, 4]);
}

/// The skipped draw step draws nothing and is never begun (CR 504, 614.10); the one after it is.
#[test]
fn a_skip_of_the_next_draw_step_skips_one_of_that_player() {
    let (mut g, _) = game(&BEAR);
    skip_next(&mut g, P1, SkippedPart::DrawStep);
    until_step(&mut g, 2, Step::Upkeep);
    let library = g.state.zone(Zone::library(P1)).len();
    until_step(&mut g, 2, Step::PrecombatMain);
    assert_eq!(g.state.zone(Zone::library(P1)).len(), library, "nothing was drawn");
    assert!(g.state.effects.is_empty(), "the skip is used up");
    until_step(&mut g, 4, Step::PrecombatMain);
    assert_eq!(turns_with(&g, Step::Draw), vec![3, 4], "P0's first is skipped by CR 103.8a, P1's turn 2 by the effect");
    assert_eq!(g.state.zone(Zone::library(P1)).len(), library - 1);
}
