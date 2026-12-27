//! "[Player] skips all combat phases of their next turn" (CR 500.11, 614.10): the turn the effect is made in keeps its combat,
//! the player's next turn goes from its first main phase to its second with no combat step begun, and the turn after has a
//! combat again. An effect waiting for the player's next combat phase waits past a skipped one (CR 614.10a, 724.1b). Over test
//! cards.

use crate::{Game, Setup};
use cantrip_api::*;

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

static FILLER: CardDef = CardDef { name: "Combat Skip Test Filler", has_cost: false, types: TypeSet::of(&[CardType::Land]), ..CardDef::BLANK };

/// Runs the game, passing and declaring nothing, until `stop` is true of the game as a question is asked.
fn until(g: &mut Game, stop: impl Fn(&Game) -> bool) {
    for _ in 0..400 {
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

/// A game of two about to begin with P0's turn 1, P1 told to skip the combat phases of their next turn, turn 2. With `controlled`,
/// P0 also controls P1 during P1's next combat phase.
fn game(controlled: bool) -> Game {
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER])));
    let deck = vec![table.id_of(&FILLER); 30];
    let mut g = Game::new(table, &Setup { decks: vec![deck.clone(), deck], ..Default::default() });
    g.verify = true;
    let source = g.state.push_obj(Obj::new(table.id_of(&FILLER), P0, Zone::BATTLEFIELD));
    g.state.zone_push(Zone::BATTLEFIELD, source);
    let mut push = |kind: EffectKind, duration: Duration| {
        let timestamp = g.state.timestamp();
        g.state.effect_push(ContinuousEffect { source, controller: P0, timestamp, affected: source, kind, duration, words: Words::NONE });
    };
    push(EffectKind::SkipEvery { player: P1, part: SkippedPart::CombatPhase }, Duration::DuringNextTurnOf(P1));
    if controlled {
        push(EffectKind::ControlNext { player: P1, window: ControlWindow::CombatPhase }, Duration::Indefinite);
    }
    g
}

/// The turns a step was begun in, by the event log.
fn turns_with(g: &Game, wanted: Step) -> Vec<u32> {
    g.log.iter().filter(|r| matches!(r.event, Event::StepBegan { step } if step == wanted)).map(|r| r.turn).collect()
}

#[test]
fn only_the_next_turn_of_the_player_named_has_no_combat() {
    let mut g = game(false);
    until(&mut g, |g| g.state.turn.number == 2 && g.state.turn.step() == Step::PostcombatMain);
    assert_eq!(turns_with(&g, Step::BeginCombat), vec![1], "turn 1, the other player's, had a combat, turn 2 none");
    until(&mut g, |g| g.state.turn.number == 4 && g.state.turn.step() == Step::PostcombatMain);
    for step in [Step::BeginCombat, Step::EndOfCombat] {
        assert_eq!(turns_with(&g, step), vec![1, 3, 4], "no step of the skipped phase began, and the effect ended with turn 2");
    }
    assert!(g.state.effects.is_empty());
}

#[test]
fn an_effect_waiting_for_the_next_combat_phase_waits_past_a_skipped_one() {
    let mut g = game(true);
    until(&mut g, |g| g.state.turn.number == 2 && g.state.turn.step() == Step::PostcombatMain);
    assert_eq!(g.state.player_controller(P1), P1);
    until(&mut g, |g| g.state.turn.number == 4 && g.state.turn.step() == Step::BeginCombat);
    assert_eq!(g.state.player_controller(P1), P0, "the combat of turn 4 is the next one P1 took");
}

/// "Skips all combat phases" of this turn beside "skips their next combat phase this turn" (CR 616.1): whichever applies, no combat phase of
/// the turn is left and both end with it, so nothing is asked (`until` answers no such question). Beside one that waits the player chooses, and
/// the one that waits is used up or skips the combat phase of the turn after.
#[test]
fn a_skip_of_the_whole_turn_is_asked_about_only_beside_one_that_waits() {
    let skip = |g: &mut Game, duration: Duration| {
        let (source, timestamp) = (g.state.battlefield()[0], g.state.timestamp());
        let kind = EffectKind::SkipNext { player: P1, part: SkippedPart::CombatPhase };
        g.state.effect_push(ContinuousEffect { source, controller: P0, timestamp, affected: source, kind, duration, words: Words::NONE });
    };
    let mut g = game(false);
    // A turn it ends with, as "this turn" said in turn 2 is.
    skip(&mut g, Duration::EndOfNextTurnOf(P1));
    until(&mut g, |g| g.state.turn.number == 4 && g.state.turn.step() == Step::PostcombatMain);
    assert_eq!(turns_with(&g, Step::BeginCombat), vec![1, 3, 4]);
    assert!(g.state.effects.is_empty());

    for (choice, fought) in [(0, vec![1, 3, 4]), (1, vec![1, 3])] {
        let mut g = game(false);
        skip(&mut g, Duration::Indefinite);
        until(&mut g, |g| matches!(g.pending().map(|r| &r.kind), Some(RequestKind::ChooseReplacement { .. })));
        let request = g.pending().cloned().unwrap();
        g.answer(request.id, request.player, Answer::Index(choice)).unwrap();
        until(&mut g, |g| g.state.turn.number == 4 && g.state.turn.step() == Step::PostcombatMain);
        assert_eq!(turns_with(&g, Step::BeginCombat), fought);
        assert!(g.state.effects.is_empty());
    }
}
