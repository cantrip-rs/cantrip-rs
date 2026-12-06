//! A bare `! Bot1.PayCost` judges Bot1's next "unless pays" question (#3839): met first by the payment of a cast or an
//! activation, which offers no `PayCost` to refuse, it fails as proving nothing instead of holding without judging.

use cantrip_script::{GameScript, ScriptFailure, run};

/// Bot1 casts a Mox Ruby, Bot2 plays an Island, and on turn 3 `actions` from line 15; Bot2 holds Force Spike ("Counter
/// target spell unless its controller pays {1}"). Bot2 at `life` at the end.
fn spike(actions: &str, life: i32) -> Result<(), ScriptFailure> {
    let text = format!(
        "[Bot1 Deck]\nMox Ruby\nLightning Bolt\nIsland x18\n\n[Bot2 Deck]\nIsland\nForce Spike\nIsland x18\n\n[Actions]\nBot1.Hand.Mox Ruby.Cast\nBot2.Hand.Island.Play\n[T3 Bot1.Main1]\n{actions}\n\n[Expect]\nBot2.Life = {life}\n"
    );
    run(&GameScript::parse(&text, "unless-pays-refusal").unwrap()).map(|_| ())
}

/// Bot2's Force Spike on Bot1's Lightning Bolt, Bot2 paying with its Island.
const SPIKE: &str = "Bot2.Battlefield.Island.Activate\nBot2.Hand.Force Spike.Cast(Stack.Lightning Bolt)";

#[test]
fn a_bare_refusal_at_the_unless_pays_question_it_means_holds() {
    // The Mox's {R} spent on the Bolt, Bot1 has nothing to pay the {1} with: the Bolt is countered.
    spike(&format!("Bot1.Battlefield.Mox Ruby.Activate\nBot1.Hand.Lightning Bolt.Cast(Bot2)\n{SPIKE}\n! Bot1.PayCost"), 20).unwrap();
}

#[test]
fn a_bare_refusal_met_first_by_a_cast_s_payment_proves_nothing() {
    // The Mox untapped as the Bolt is cast: its payment asks for mana abilities first, and offers no `PayCost` to refuse.
    let f = spike(&format!("Bot1.Hand.Lightning Bolt.Cast(Bot2)\n! Bot1.PayCost\n{SPIKE}"), 20).expect_err("the cast's payment is no unless-pays question");
    assert!(
        f.message.contains(
            "line 16: ! Bot1.PayCost proves nothing: it judges Bot1's next \"unless pays\" question, but Bot1 was asked first to pay for the cast or activation of Lightning Bolt"
        ) && f.message.contains("`! Bot1.PayCost(Mana: short)`"),
        "{}",
        f.report
    );
}
