//! An answer a line gives to a question the engine never asks fails the scenario, naming the line, once nothing can ask it
//! any more: what a cast or activation line names for its questions (`X:`, `Kicked:`, `Delve:`, `Colors:`) by the time that
//! cast or activation is over, and a line after a handover at once. A whole line under the cursor that is never asked already
//! fails, as an action line never offered does (`TURNS_TO_WAIT`).

use cantrip_script::{GameScript, ScriptFailure, run};

/// Two Mox Rubies cast from the opening hand (lines 12 and 13), then `actions` from line 14, two Lightning Bolts and Fireball
/// in hand; Bot2 at `life` at the end.
fn play(actions: &str, life: i32) -> Result<(), ScriptFailure> {
    let text = format!(
        "[Bot1 Deck]\nMox Ruby\nMox Ruby\nLightning Bolt x2\nFireball\nMountain x15\n\n[Bot2 Deck]\nIsland x20\n\n[Actions]\nBot1.Hand.Mox Ruby.Cast\nBot1.Hand.Mox Ruby.Cast\n{actions}\n\n[Expect]\nBot2.Life = {life}\n"
    );
    run(&GameScript::parse(&text, "unused-answers").unwrap()).map(|_| ())
}

fn failure(actions: &str, life: i32) -> ScriptFailure {
    play(actions, life).expect_err("an answer no question took")
}

/// Orcish Lumberjack ("{T}, Sacrifice a Forest: Add three mana in any combination of {R} and/or {G}") cast off a Mountain on
/// turn 1; on turn 3, after the Forest is played (line 17), `actions` from line 18, Grizzly Bears in hand; Bot1's pool at the
/// end is `mana`.
fn lumberjack(actions: &str, mana: &str) -> Result<(), ScriptFailure> {
    let text = format!(
        "[Bot1 Deck]\nMountain\nOrcish Lumberjack\nForest\nGrizzly Bears\nMountain x16\n\n[Bot2 Deck]\nIsland x20\n\n[Actions]\nBot1.Hand.Mountain.Play\nBot1.Battlefield.Mountain.Activate\nBot1.Hand.Orcish Lumberjack.Cast\nBot1.Pass\n[T3 Bot1.Main1]\nBot1.Hand.Forest.Play\n{actions}\n\n[Expect]\nTurn = 3\nBot1.Mana = {mana}\n"
    );
    run(&GameScript::parse(&text, "unused-answers").unwrap()).map(|_| ())
}

#[test]
fn a_script_whose_answers_are_all_taken_passes() {
    play("Bot1.Battlefield.Mox Ruby#1.Activate\nBot1.Battlefield.Mox Ruby#2.Activate\nBot1.Hand.Fireball.Cast(X: 1)\nBot1.Target(Bot2)\nBot1.Pass\nBot2.Pass", 19).unwrap();
}

#[test]
fn an_x_on_a_spell_that_announces_none_fails_its_line() {
    let f = failure("Bot1.Battlefield.Mox Ruby#1.Activate\nBot1.Hand.Lightning Bolt.Cast(Bot2; X: 3)\nBot1.Pass\nBot2.Pass", 17);
    assert!(f.message.contains("line 15: Bot1.Hand.Lightning Bolt.Cast(Bot2; X: 3) names X: 3, but no X was announced"), "{}", f.report);
}

#[test]
fn kicks_on_a_spell_with_no_kicker_fail_its_line() {
    let f = failure("Bot1.Battlefield.Mox Ruby#1.Activate\nBot1.Hand.Lightning Bolt.Cast(Bot2; Kicked: 1)\nBot1.Pass\nBot2.Pass", 17);
    assert!(f.message.contains("line 15: ") && f.message.contains("names Kicked: 1, but no number of kicks was announced"), "{}", f.report);
}

#[test]
fn an_x_cancelled_before_it_is_announced_fails_its_line() {
    let f = failure("Bot1.Battlefield.Mox Ruby#1.Activate\nBot1.Battlefield.Mox Ruby#2.Activate\nBot1.Hand.Fireball.Cast(X: 5)\nBot1.Cancel", 20);
    assert!(f.message.contains("line 16: ") && f.message.contains("names X: 5, but no X was announced"), "{}", f.report);
}

#[test]
fn cards_to_delve_that_the_payment_never_offers_fail_its_line() {
    let f = failure("Bot1.Battlefield.Mox Ruby#1.Activate\nBot1.Hand.Lightning Bolt.Cast(Bot2; Delve: 1)\nBot1.Pass\nBot2.Pass", 17);
    assert!(f.message.contains("line 15: ") && f.message.contains("names Delve: 1, but the payment offered 1 fewer graveyard cards to exile"), "{}", f.report);
}

#[test]
fn colors_for_a_question_the_ability_never_asks_fail_its_line() {
    let f = failure("Bot1.Battlefield.Mox Ruby#1.Activate(Colors: Red)\nBot1.Hand.Lightning Bolt.Cast(Bot2)\nBot1.Pass\nBot2.Pass", 17);
    assert!(f.message.contains("line 14: Bot1.Battlefield.Mox Ruby#1.Activate(Colors: Red) names Colors: Red, but no question asked for colors"), "{}", f.report);
}

#[test]
fn colors_that_do_not_answer_the_question_fail_its_line() {
    let f = lumberjack("Bot1.Battlefield.Orcish Lumberjack.Activate(Sacrifice: Forest; Colors: R,R)", "{R}{R}").expect_err("two colors for three mana");
    assert!(
        f.message.contains("line 18: Bot1.Battlefield.Orcish Lumberjack.Activate(Sacrifice: Forest; Colors: R,R) names Colors: Red, Red, but the question asks for 3 of"),
        "{}",
        f.report
    );
}

#[test]
fn a_mana_ability_activated_while_paying_takes_its_colors() {
    // The first color on offer three times over would leave {R}; the line's three green leave {G} once {1}{G} is paid.
    lumberjack("Bot1.Hand.Grizzly Bears.Cast\nBot1.Battlefield.Orcish Lumberjack.Activate(Sacrifice: Forest; Colors: G,G,G)\nBot1.Pass\nBot2.Pass", "{G}").unwrap();
}

#[test]
fn a_line_after_a_handover_is_never_played_and_fails() {
    let f = failure("[Handover Bot1.Pass]\nBot1.Pass", 20);
    assert!(f.message.contains("line 15: Bot1.Pass is never played: the script hands the position over at line 14"), "{}", f.report);
}

#[test]
fn a_refused_x_after_a_cast_that_announces_none_holds() {
    // The other Lightning Bolt in hand, with the second Ruby's {R} to cast it, is offered: as an ordinary refusal the line
    // would fail. Right after the cast it is about that cast, which announced no X.
    play(
        "Bot1.Battlefield.Mox Ruby#1.Activate\nBot1.Battlefield.Mox Ruby#2.Activate\nBot1.Hand.Lightning Bolt.Cast(Bot2)\n! Bot1.Hand.Lightning Bolt.Cast(Bot2; X: 3)\nBot1.Pass\nBot2.Pass",
        17,
    )
    .unwrap();
}

#[test]
fn a_refused_x_after_a_cast_taken_back_at_its_announcement_is_an_ordinary_refusal() {
    // Cancelled as X is announced, the cast is over: Fireball may still be cast from the {R}{R}, with X 1.
    let f = failure(
        "Bot1.Battlefield.Mox Ruby#1.Activate\nBot1.Battlefield.Mox Ruby#2.Activate\nBot1.Hand.Fireball.Cast\nBot1.Cancel\n! Bot1.Hand.Fireball.Cast(X: 1)",
        20,
    );
    assert!(f.message.contains("line 18 says") && f.message.contains("must not be offered, but it is"), "{}", f.report);
}

#[test]
fn a_refused_x_naming_another_copy_than_the_cast_is_an_ordinary_refusal() {
    // The first Lightning Bolt is cast; the refusal names any Bolt in hand, and the second may still be cast.
    let f = failure(
        "Bot1.Battlefield.Mox Ruby#1.Activate\nBot1.Battlefield.Mox Ruby#2.Activate\nBot1.Hand.Lightning Bolt#1.Cast(Bot2)\n! Bot1.Hand.Lightning Bolt.Cast(Bot2; X: 3)",
        17,
    );
    assert!(f.message.contains("line 17: ! Bot1.Hand.Lightning Bolt.Cast(Bot2; X: 3) must not be offered, but it is"), "{}", f.report);
}

#[test]
fn convoke_names_the_payment_never_offers_fail_its_line() {
    let f = failure("Bot1.Battlefield.Mox Ruby#1.Activate\nBot1.Hand.Lightning Bolt.Cast(Bot2; Convoke: Mox Ruby)\nBot1.Pass\nBot2.Pass", 17);
    assert!(f.message.contains("line 15: ") && f.message.contains("names Convoke: Mox Ruby, but the payment never offered to tap Mox Ruby"), "{}", f.report);
}

#[test]
fn a_refused_delve_where_delve_could_offer_nothing_proves_nothing() {
    // Mind Stone's {2} from a Ruby's {R}, a Sapphire's {U} and a Jet's {B} is asked (more than one way to pay it), with no card
    // in the graveyard.
    let text = "[Bot1 Deck]\nMox Ruby\nMox Sapphire\nMox Jet\nMind Stone\nMountain x16\n\n[Bot2 Deck]\nIsland x20\n\n[Actions]\nBot1.Hand.Mox Ruby.Cast\nBot1.Hand.Mox Sapphire.Cast\nBot1.Hand.Mox Jet.Cast\nBot1.Battlefield.Mox Ruby.Activate\nBot1.Battlefield.Mox Sapphire.Activate\nBot1.Battlefield.Mox Jet.Activate\nBot1.Hand.Mind Stone.Cast\n! Bot1.PayCost(Delve: 1)\n\n[Expect]\nBot1.Battlefield.Count = 4\n";
    let f = run(&GameScript::parse(text, "unused-answers").unwrap()).map(|_| ()).expect_err("an empty graveyard offers nothing to delve");
    assert!(f.message.contains("line 19: ") && f.message.contains("proves nothing: the player's graveyard holds no card to exile"), "{}", f.report);
}

#[test]
fn spend_on_a_mana_ability_with_no_payment_under_way_fails_its_line() {
    // Drain Power has Bot1 activate its Island's mana ability as it resolves (CR 117.2e): nothing is being paid for.
    let text = "[Bot1 Deck]\nIsland x20\n\n[Bot2 Deck]\nIsland\nIsland\nDrain Power\nIsland x17\n\n[Actions]\nBot1.Hand.Island.Play\n[T2 Bot2.Main1]\nBot2.Hand.Island.Play\n[T4 Bot2.Main1]\nBot2.Hand.Island.Play\nBot2.Battlefield.Island#1.Activate\nBot2.Battlefield.Island#2.Activate\nBot2.Hand.Drain Power.Cast(Bot1)\nBot2.Pass\nBot1.Pass\nBot1.Battlefield.Island.Activate(Spend: U)\n\n[Expect]\nBot2.Mana = {U}\n";
    let f = run(&GameScript::parse(text, "unused-answers").unwrap()).map(|_| ()).expect_err("Spend: with nothing to pay");
    assert!(f.message.contains("line 21: Bot1.Battlefield.Island.Activate(Spend: U) names Spend:, but no payment is under way for it to pay"), "{}", f.report);
}

#[test]
fn a_refused_x_after_a_cast_that_announces_it_fails() {
    let f = failure(
        "Bot1.Battlefield.Mox Ruby#1.Activate\nBot1.Battlefield.Mox Ruby#2.Activate\nBot1.Hand.Fireball.Cast(X: 1)\n! Bot1.Hand.Fireball.Cast(X: 1)",
        19,
    );
    assert!(f.message.contains("line 17 says") && f.message.contains("must not be allowed"), "{}", f.report);
}
