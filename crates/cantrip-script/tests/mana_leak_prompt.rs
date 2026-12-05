use cantrip_engine::*;
use cantrip_script::{run, GameScript};

const SCENARIO: &str =
    include_str!("../../../scenarios/mana-leak-asks-in-words-true-to-a-spell-that-cant-be-countered-and-one-that-can-in-the-browser.cantrip");

/// The payment question the scenario reaches at its `n`th `! Bot1.PayCost` (from 1), and the name of what it is about.
fn asked(n: usize) -> (Question, String) {
    let prefix = SCENARIO.split("! Bot1.PayCost").take(n).collect::<Vec<_>>().join("! Bot1.PayCost");
    let script = GameScript::parse(&format!("{prefix}[Handover Bot1.Decline]\n"), "mana-leak-prompt").unwrap();
    let game = run(&script).unwrap_or_else(|failure| panic!("{}", failure.report)).game;
    let request = game.pending().unwrap();
    assert_eq!(request.player, PlayerId(0));
    let RequestKind::UnlessPays { source, subject, question, .. } = &request.kind else { panic!("expected payment question") };
    assert_eq!(game.card(game.obj(*source).card).name, "Mana Leak");
    (**question, game.card(game.obj(*subject).card).name.to_owned())
}

/// Abrupt Decay can't be countered (CR 101.2): Mana Leak still asks (CR 118.12a), in words that say so.
#[test]
fn a_spell_that_cant_be_countered_is_asked_in_words_that_say_so() {
    let (question, subject) = asked(1);
    assert_eq!(subject, "Abrupt Decay");
    assert_eq!(question.ask, "pay {cost}? {subject} can't be countered");
    assert_eq!(question.detail, "Declining counters nothing");
    assert_eq!((question.yes, question.no), ("Pay {cost}", "Don't pay"));
    assert_eq!(question.verb, "Countered");
}

/// Memnite can be countered: the question is the one it always was.
#[test]
fn a_spell_that_can_be_countered_is_asked_as_before() {
    let (question, subject) = asked(2);
    assert_eq!(subject, "Memnite");
    assert_eq!(question, cantrip_api::intrinsic::COUNTERED_UNLESS_PAID);
}
