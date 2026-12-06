use cantrip_engine::*;
use cantrip_script::{run, GameScript};

const COUNTERED: &str = include_str!("../../../scenarios/mana-vortex-counters-when-a-land-is-not-sacrificed.cantrip");
const UNCOUNTERABLE: &str =
    include_str!("../../../scenarios/mana-vortex-that-cant-be-countered-still-offers-the-sacrifice-and-resolves-when-declined.cantrip");
const GONE: &str =
    include_str!("../../../scenarios/mana-vortex-countered-in-response-to-its-trigger-still-offers-the-sacrifice-with-nothing-left-to-counter.cantrip");

/// The sacrifice question `scenario` reaches at its first `Bot1.Decline`, asked of Bot1 about Mana Vortex by its cast trigger.
fn asked(scenario: &str) -> Question {
    let at = scenario.find("\nBot1.Decline").expect("the scenario declines the sacrifice");
    let prefix = &scenario[..at];
    let script = GameScript::parse(&format!("{prefix}\n[Handover Bot1.Decline]\n"), "mana-vortex-prompt").unwrap();
    let game = run(&script).unwrap_or_else(|failure| panic!("{}", failure.report)).game;
    let request = game.pending().unwrap();
    assert_eq!(request.player, PlayerId(0));
    let RequestKind::UnlessPays { source, subject, question, .. } = &request.kind else { panic!("expected the sacrifice question") };
    assert_eq!(game.card(game.obj(*source).card).name, "Mana Vortex");
    assert_eq!(game.card(game.obj(*subject).card).name, "Mana Vortex");
    **question
}

/// A Mana Vortex that can be countered is asked as it always was: sacrifice a land, or counter it.
#[test]
fn a_vortex_that_can_be_countered_is_asked_as_before() {
    let question = asked(COUNTERED);
    assert_eq!((question.verb, question.ask, question.detail), ("Pay", "sacrifice a land, or counter {subject}?", ""));
    assert_eq!((question.yes, question.no), ("Sacrifice a land", "Counter {subject}"));
}

/// One that can't be countered (Veil of Summer resolved first, CR 101.2) is still offered the sacrifice (CR 118.12a), in
/// words that say so, with no "Counter" button.
#[test]
fn a_vortex_that_cant_be_countered_is_asked_in_words_that_say_so() {
    let question = asked(UNCOUNTERABLE);
    assert_eq!(question.verb, "Pay");
    assert_eq!(question.ask, "sacrifice a land? {subject} can't be countered");
    assert_eq!(question.detail, "Not sacrificing counters nothing");
    assert_eq!((question.yes, question.no), ("Sacrifice a land", "Don't sacrifice"));
}

/// One countered in response to its own trigger has left the stack: nothing is left to counter.
#[test]
fn a_vortex_that_has_left_the_stack_is_asked_with_nothing_left_to_counter() {
    let question = asked(GONE);
    assert_eq!(question.verb, "Pay");
    assert_eq!(question.ask, "sacrifice a land? There is nothing left to counter");
    assert_eq!(question.detail, "Not sacrificing counters nothing");
    assert_eq!((question.yes, question.no), ("Sacrifice a land", "Don't sacrifice"));
}
