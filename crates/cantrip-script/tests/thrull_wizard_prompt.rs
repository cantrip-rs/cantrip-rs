use cantrip_engine::*;
use cantrip_script::{run, GameScript};

const SCENARIO: &str =
    include_str!("../../../scenarios/thrull-wizard-on-a-spell-that-cant-be-countered-asks-both-payments-and-the-spell-resolves.cantrip");

/// The payment question the scenario reaches at its `n`th `! Bot2.PayCost` (from 1).
fn asked(n: usize) -> Question {
    let prefix = SCENARIO.split("! Bot2.PayCost").take(n).collect::<Vec<_>>().join("! Bot2.PayCost");
    let script = GameScript::parse(&format!("{prefix}[Handover Bot2.Decline]\n"), "thrull-wizard-prompt").unwrap();
    let game = run(&script).unwrap_or_else(|failure| panic!("{}", failure.report)).game;
    let request = game.pending().unwrap();
    assert_eq!(request.player, PlayerId(1));
    let RequestKind::UnlessPays { subject, question, .. } = &request.kind else { panic!("expected payment question") };
    assert_eq!(game.card(game.obj(*subject).card).name, "Abrupt Decay");
    **question
}

/// Abrupt Decay can't be countered (CR 101.2): both of Thrull Wizard's payments are still offered (CR 118.12a), and neither
/// says paying saves the spell or declining counters it.
#[test]
fn both_payments_say_the_spell_cant_be_countered() {
    assert_eq!(asked(1).ask, "pay {cost}, or consider paying {3} instead? {subject} can't be countered");
    assert_eq!(asked(2), cantrip_api::intrinsic::UNCOUNTERABLE_UNLESS_PAID);
}
