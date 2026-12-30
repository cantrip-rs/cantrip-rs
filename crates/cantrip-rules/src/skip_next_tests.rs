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

static TOO_LATE_THIS_TURN: CardDef = CardDef {
    name: "Skip Next Test Too Late This Turn",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(
        when(EventMask::STEP_BEGAN, begins::<2, { Step::PostcombatMain as u8 }>),
        |g, item| {
            g.skip_next_for(item, P1, SkippedPart::CombatPhase, Duration::EndOfTurn);
            Ok(())
        },
        "Skip your next combat phase this turn.",
    )],
    ..CardDef::BLANK
};

static BOTH_SKIPS: CardDef = CardDef {
    name: "Skip Next Test Both Skips",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(
        when(EventMask::STEP_BEGAN, begins::<2, { Step::Upkeep as u8 }>),
        |g, item| {
            g.skip_next(item, P1, SkippedPart::CombatPhase);
            g.end_sentence();
            g.skip_next_for(item, P1, SkippedPart::CombatPhase, Duration::EndOfTurn);
            Ok(())
        },
        "Skip your next combat phase. Skip your next combat phase this turn.",
    )],
    ..CardDef::BLANK
};

/// Two extra turns, the second of which is taken first (CR 500.7); the untap step of the other is skipped. It taps in every turn,
/// so that each untap step there is untaps it.
static TWO_EXTRA_TURNS: CardDef = CardDef {
    name: "Skip Next Test Two Extra Turns",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        triggered(
            when(EventMask::STEP_BEGAN, begins::<1, { Step::Upkeep as u8 }>),
            |g, item| {
                let turn = g.add_extra_turn(P1).expect("the player is in the game");
                g.end_sentence();
                g.skip_every(item, P1, SkippedPart::UntapStep, Duration::EndOfExtraTurn(turn));
                g.end_sentence();
                g.add_extra_turns(P1, 1);
                Ok(())
            },
            "Take an extra turn after this one. Skip the untap step of that turn. Take an extra turn after this one.",
        ),
        triggered(
            when(EventMask::STEP_BEGAN, |_, _, event| if matches!(event, Event::StepBegan { step: Step::PrecombatMain }) { Fired::PLAIN } else { None }),
            |g, item| {
                g.tap(item.object);
                Ok(())
            },
            "At the beginning of each precombat main phase, tap this.",
        ),
    ],
    ..CardDef::BLANK
};

/// "Skip your draw step this turn", in a turn that gets another beginning phase, as P1's every turn does.
static WHOLE_TURN: CardDef = CardDef {
    name: "Skip Next Test Whole Turn",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        triggered(
            when(EventMask::STEP_BEGAN, begins::<2, { Step::Upkeep as u8 }>),
            |g, item| {
                g.skip_every(item, P1, SkippedPart::DrawStep, Duration::EndOfTurn);
                Ok(())
            },
            "Skip your draw step this turn.",
        ),
        triggered(
            when(EventMask::STEP_BEGAN, |q, _, event| {
                if q.state().turn.active == P1 && matches!(event, Event::StepBegan { step: Step::PostcombatMain }) { Fired::PLAIN } else { None }
            }),
            |g, _| {
                g.add_phases(PhaseAnchor::Current, &[PhaseSpec::Whole(Phase::Beginning)]);
                Ok(())
            },
            "There is an additional beginning phase after this phase.",
        ),
    ],
    ..CardDef::BLANK
};

/// "Skip each main phase this turn", in a turn that gets another main phase, as P1's every turn does.
static MAIN_PHASES: CardDef = CardDef {
    name: "Skip Next Test Main Phases",
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        triggered(
            when(EventMask::STEP_BEGAN, begins::<2, { Step::Upkeep as u8 }>),
            |g, item| {
                g.skip_every(item, P1, SkippedPart::MainPhase, Duration::EndOfTurn);
                Ok(())
            },
            "Skip each main phase this turn.",
        ),
        triggered(
            when(EventMask::STEP_BEGAN, |q, _, event| {
                if q.state().turn.active == P1 && matches!(event, Event::StepBegan { step: Step::BeginCombat }) { Fired::PLAIN } else { None }
            }),
            |g, _| {
                g.add_phases(PhaseAnchor::Current, &[PhaseSpec::Whole(Phase::Main)]);
                Ok(())
            },
            "There is an additional main phase after this phase.",
        ),
    ],
    ..CardDef::BLANK
};

/// "Players skip their untap steps."
static NO_UNTAP: CardDef = CardDef {
    name: "Skip Next Test No Untap",
    types: TypeSet::of(&[CardType::Enchantment]),
    skip_steps: &[SkipStep { applies: |_, _, _| true, step: Step::Untap }],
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
    let table: &'static CardTable = Box::leak(Box::new(CardTable::new([&FILLER, &BEAR, &LATE_SKIP, &UPKEEPS, &TOO_LATE_THIS_TURN, &BOTH_SKIPS, &TWO_EXTRA_TURNS, &WHOLE_TURN, &MAIN_PHASES, &NO_UNTAP])));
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

/// Runs the game to the choice of which skip applies (CR 616.1), which P1 is asked in turn `number` about `part`, and answers it.
fn choose(g: &mut Game, number: u32, part: SkippedPart, choice: u8) {
    until(g, |g| matches!(g.pending().map(|r| &r.kind), Some(RequestKind::ChooseReplacement { .. })));
    let request = g.pending().cloned().unwrap();
    assert_eq!((request.player, g.state.turn.number), (P1, number));
    let RequestKind::ChooseReplacement { sources, hints, turn: false, part: asked, .. } = &request.kind else { panic!("{:?}", request.kind) };
    assert_eq!((*asked, sources.len()), (Some(part), 2));
    assert!(hints.iter().all(|hint| hint.contains(part.name())), "{hints:?}");
    g.answer(request.id, request.player, Answer::Index(choice)).unwrap();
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

/// "Skips their next combat phase this turn" (CR 611.2a): it ends with the turn, so it skips nothing of the next.
#[test]
fn a_skip_for_this_turn_ends_with_the_turn() {
    let (mut g, _) = game(&TOO_LATE_THIS_TURN);
    until_step(&mut g, 2, Step::End);
    assert_eq!(g.state.effects.len(), 1, "it was made after the combat phase");
    until_step(&mut g, 4, Step::PostcombatMain);
    assert_eq!(turns_with(&g, Step::BeginCombat), vec![1, 2, 3, 4]);
    assert!(g.state.effects.is_empty(), "it ended unused");
}

/// A skip that waits and one that ends with the turn (CR 616.1): the player says which one the phase uses up.
#[test]
fn the_player_chooses_between_a_skip_that_waits_and_one_that_ends() {
    for (choice, fought) in [(0, vec![1, 3, 4]), (1, vec![1, 3])] {
        let (mut g, _) = game(&BOTH_SKIPS);
        choose(&mut g, 2, SkippedPart::CombatPhase, choice);
        until_step(&mut g, 4, Step::PostcombatMain);
        assert_eq!(turns_with(&g, Step::BeginCombat), fought);
        assert!(g.state.effects.is_empty());
    }
}

/// "Skip your draw step this turn" (CR 500.8, 614.10) is not used up: turn 2 has neither its draw step nor the additional one, and P1's
/// next turn has both.
#[test]
fn a_skip_of_the_whole_turn_skips_an_additional_step_too() {
    let (mut g, _) = game(&WHOLE_TURN);
    until_step(&mut g, 4, Step::End);
    assert_eq!(turns_with(&g, Step::Draw), vec![3, 4, 4]);
    assert_eq!(turns_with(&g, Step::Upkeep), vec![1, 2, 2, 3, 4, 4], "the additional phases came");
    assert!(g.state.effects.is_empty(), "it ended with its turn");
}

/// "Each instance of the main phase this turn" (CR 505.1, 614.10): the precombat one, the postcombat one and one an effect adds, and
/// none of another turn. The combat phase between them goes on.
#[test]
fn a_skip_of_every_main_phase_skips_both_kinds_and_an_additional_one() {
    let (mut g, _) = game(&MAIN_PHASES);
    until_step(&mut g, 4, Step::End);
    assert_eq!(turns_with(&g, Step::PrecombatMain), vec![1, 3, 4]);
    assert_eq!(turns_with(&g, Step::PostcombatMain), vec![1, 3, 4, 4]);
    assert_eq!(turns_with(&g, Step::BeginCombat), vec![1, 2, 3, 4]);
    assert!(g.state.effects.is_empty(), "it ended with its turn");
}

/// "Skip the untap step of that turn" waits for that extra turn, and passes over the untap step of a turn of the player's that is
/// not it: here the extra turn created after it, which is taken before it (CR 500.7).
#[test]
fn a_skip_of_an_extra_turn_waits_for_that_turn() {
    let (mut g, held) = game(&TWO_EXTRA_TURNS);
    until_step(&mut g, 6, Step::Upkeep);
    let untapped: Vec<u32> = g.log.iter().filter(|r| matches!(r.event, Event::Untapped { permanent } if permanent == held)).map(|r| r.turn).collect();
    assert_eq!(untapped, [2, 4, 6], "P1 has turns 2, 3, 4 and 6, and turn 3 is that turn");
    assert!(g.state.effects.is_empty(), "it ended with its turn");
}

/// Five skips of the next combat phase (CR 614.10a) skip the player's next five, whenever those come, and nothing is asked.
#[test]
fn five_skips_of_the_next_combat_phase_skip_five() {
    let (mut g, _) = game(&BEAR);
    for _ in 0..5 {
        skip_next(&mut g, P1, SkippedPart::CombatPhase);
    }
    until_step(&mut g, 12, Step::PostcombatMain);
    assert_eq!(turns_with(&g, Step::BeginCombat), vec![1, 3, 5, 7, 9, 11, 12]);
    assert!(g.state.effects.is_empty());
}

/// "Players skip their untap steps" and "skip your next untap step" (CR 616.1): the player chooses which applies. The one that waits
/// is used up only when it is chosen, and asked about again at each untap step until then (CR 614.10a).
#[test]
fn a_static_skip_and_one_that_waits_are_the_players_choice() {
    let (mut g, _) = game(&NO_UNTAP);
    skip_next(&mut g, P1, SkippedPart::UntapStep);
    choose(&mut g, 2, SkippedPart::UntapStep, 1);
    until_step(&mut g, 2, Step::Upkeep);
    assert_eq!(g.state.effects.len(), 1, "not applied, it waits");
    choose(&mut g, 4, SkippedPart::UntapStep, 0);
    until_step(&mut g, 4, Step::Upkeep);
    assert!(g.state.effects.is_empty(), "applied, it is used up");
    // With the static one alone nothing is asked (`until` answers no such question).
    until_step(&mut g, 6, Step::Upkeep);
    assert_eq!(turns_with(&g, Step::Untap), Vec::<u32>::new());
}

/// An additional draw step of the turn is asked about anew: the skip of the whole turn applied to the first, the one that waits to
/// the second.
#[test]
fn an_additional_step_is_a_choice_of_its_own() {
    let (mut g, _) = game(&WHOLE_TURN);
    skip_next(&mut g, P1, SkippedPart::DrawStep);
    choose(&mut g, 2, SkippedPart::DrawStep, 1);
    until_step(&mut g, 2, Step::PrecombatMain);
    assert_eq!(g.state.effects.len(), 2);
    choose(&mut g, 2, SkippedPart::DrawStep, 0);
    until_step(&mut g, 4, Step::End);
    assert_eq!(turns_with(&g, Step::Draw), vec![3, 4, 4]);
    assert!(g.state.effects.is_empty());
}

/// The first draw step of a game of two is skipped by a rule, not an effect (CR 103.8a): the player's "skip your next draw step" is
/// not used up by it, and nothing is asked.
#[test]
fn the_skipped_first_draw_step_uses_no_skip_up() {
    let (mut g, _) = game(&BEAR);
    skip_next(&mut g, P0, SkippedPart::DrawStep);
    until_step(&mut g, 5, Step::PrecombatMain);
    assert_eq!(turns_with(&g, Step::Draw), vec![2, 4, 5]);
}
