use cantrip_engine::*;
use cantrip_script::{run, GameScript};

const BALOTH_SACRIFICED: &str =
    include_str!("../../../scenarios/mana-leak-on-a-spell-frenzied-baloth-protects-says-countered-once-the-baloth-is-sacrificed-while-paying.cantrip");
const HUMILITY_SACRIFICED: &str =
    include_str!("../../../scenarios/mana-leak-on-a-creature-spell-says-it-cant-be-countered-once-humility-is-sacrificed-while-paying.cantrip");

/// The payment question `scenario` reaches at its `n`th `! Bot1.PayCost` (from 1): its words then, and the payment's own
/// question.
fn asked(scenario: &str, n: usize) -> (Question, &'static Question) {
    let prefix = scenario.split("! Bot1.PayCost").take(n).collect::<Vec<_>>().join("! Bot1.PayCost");
    let script = GameScript::parse(&format!("{prefix}[Handover Bot1.Decline]\n"), "counter-unless-reworded").unwrap();
    let game = run(&script).unwrap_or_else(|failure| panic!("{}", failure.report)).game;
    let request = game.pending().unwrap();
    assert_eq!(request.player, PlayerId(0));
    let RequestKind::UnlessPays { source, subject, question, payment, .. } = &request.kind else { panic!("expected payment question") };
    assert_eq!(game.card(game.obj(*source).card).name, "Mana Leak");
    assert_eq!(game.card(game.obj(*subject).card).name, "Memnite");
    (**question, *payment)
}

/// Frenzied Baloth keeps Memnite from being countered, and the question first says so; sacrificed to Ashnod's Altar while
/// the payment is asked (CR 605.3a), it no longer does, and the question asked again says declining counters Memnite. It is
/// still the one payment.
#[test]
fn the_question_says_countered_once_the_baloth_is_sacrificed_while_paying() {
    let (first, payment) = asked(BALOTH_SACRIFICED, 1);
    assert_eq!(first, cantrip_api::intrinsic::UNCOUNTERABLE_UNLESS_PAID);
    let (again, same) = asked(BALOTH_SACRIFICED, 2);
    assert_eq!(again, cantrip_api::intrinsic::COUNTERED_UNLESS_PAID);
    assert_eq!(again.ask, "pay {cost}, or {subject} is countered?");
    assert!(std::ptr::eq(payment, same), "both asks are of one payment");
}

/// Humility, a creature under Opalescence, takes the Baloth's abilities, and the question first says Memnite is countered
/// if Bot1 declines; sacrificed to Ashnod's Altar while the payment is asked, it gives them back, and the question asked
/// again says Memnite can't be countered (CR 101.2).
#[test]
fn the_question_says_cant_be_countered_once_humility_is_sacrificed_while_paying() {
    let (first, payment) = asked(HUMILITY_SACRIFICED, 1);
    assert_eq!(first, cantrip_api::intrinsic::COUNTERED_UNLESS_PAID);
    let (again, same) = asked(HUMILITY_SACRIFICED, 2);
    assert_eq!(again, cantrip_api::intrinsic::UNCOUNTERABLE_UNLESS_PAID);
    assert_eq!((again.ask, again.no), ("pay {cost}? {subject} can't be countered", "Don't pay"));
    assert!(std::ptr::eq(payment, same), "both asks are of one payment");
}
