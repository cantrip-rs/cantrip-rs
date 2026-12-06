//! `! Bot1.PayCost(Mana: short)` says the payment of the cast under way can't be finished from what its player has (CR
//! 601.2g-h): judged at the payment past the announcement by trying every way of answering it on a fork, it fails where
//! one finishes it, where its player's priority comes first (a payment the pool makes one way is made unasked), and where
//! a mana ability may still be activated.

use cantrip_script::{GameScript, ScriptFailure, run};

/// Two Mox Rubies and a Mox Jet cast (lines 12 to 14), the Moxen `tapped` names activated (lines 15 on), then `actions`;
/// Fireball ({X}{R}) in hand. Bot2 at `life` at the end.
fn fireball(tapped: &[&str], actions: &str, life: i32) -> Result<(), ScriptFailure> {
    let taps: String = tapped.iter().map(|m| format!("Bot1.Battlefield.{m}.Activate\n")).collect();
    let text = format!(
        "[Bot1 Deck]\nMox Ruby\nMox Ruby\nMox Jet\nFireball\nIsland x16\n\n[Bot2 Deck]\nIsland x20\n\n[Actions]\nBot1.Hand.Mox Ruby.Cast\nBot1.Hand.Mox Ruby.Cast\nBot1.Hand.Mox Jet.Cast\n{taps}{actions}\n\n[Expect]\nBot2.Life = {life}\n"
    );
    run(&GameScript::parse(&text, "payment-cannot-finish").unwrap()).map(|_| ())
}

const RUBIES: [&str; 2] = ["Mox Ruby#1", "Mox Ruby#2"];
const ALL_THREE: [&str; 3] = ["Mox Ruby#1", "Mox Ruby#2", "Mox Jet"];
/// The payment refused: the cast given up, then Fireball cast again with X=1, which the {R}{R} pays.
const REFUSED_THEN_ONE: &str = "! Bot1.PayCost(Mana: short)\nBot1.Cancel\nBot1.Hand.Fireball.Cast(X: 1)\nBot1.Target(Bot2)\nBot1.Pass\nBot2.Pass";

#[test]
fn a_payment_short_of_mana_holds_and_is_then_taken_back() {
    // {3}{R} from {R}{R}{B}: not finished whatever is spent.
    fireball(&ALL_THREE, &format!("Bot1.Hand.Fireball.Cast(X: 3)\nBot1.Target(Bot2)\n{REFUSED_THEN_ONE}"), 19).unwrap();
    // Written right after the cast, it waits past the announcement and the target for the payment.
    fireball(&ALL_THREE, &format!("Bot1.Hand.Fireball.Cast(X: 3)\n{REFUSED_THEN_ONE}"), 19).unwrap();
}

#[test]
fn a_payment_that_can_be_finished_fails_the_refusal() {
    // {1}{R} from {R}{R}{B}: asked which mana pays the {1}, and finished either way.
    let f = fireball(&ALL_THREE, &format!("Bot1.Hand.Fireball.Cast(X: 1)\nBot1.Target(Bot2)\n{REFUSED_THEN_ONE}"), 18).expect_err("the payment can be finished");
    assert!(
        f.message.contains("line 20 says ! Bot1.PayCost(Mana: short), but the payment for Fireball can be finished: what it still owes, {X}{1}{R}, can be paid with what Bot1 has"),
        "{}",
        f.report
    );
}

#[test]
fn a_payment_made_one_way_unasked_fails_the_refusal() {
    // {1}{R} from {R}{R}: paid one way, so nothing is asked before Bot1's priority.
    let f = fireball(&RUBIES, "Bot1.Hand.Fireball.Cast(X: 1)\nBot1.Target(Bot2)\n! Bot1.PayCost(Mana: short)\nBot1.Pass\nBot2.Pass", 19).expect_err("the payment was made");
    assert!(f.message.contains("line 19 says ! Bot1.PayCost(Mana: short), but Bot1 was asked no payment before their priority"), "{}", f.report);
}

#[test]
fn a_mana_ability_still_offered_fails_the_refusal() {
    // A Mox Ruby and Mox Jet untapped: the window for mana abilities offers them, which the check does not try.
    let f = fireball(&["Mox Ruby#1"], &format!("Bot1.Hand.Fireball.Cast(X: 3)\nBot1.Target(Bot2)\n{REFUSED_THEN_ONE}"), 19)
        .expect_err("Mox Ruby#2 and Mox Jet may still be tapped");
    assert!(
        f.message.contains("line 18: ! Bot1.PayCost(Mana: short) is judged by what the pool") && f.message.contains("may still activate mana abilities here (Mox"),
        "{}",
        f.report
    );
}
