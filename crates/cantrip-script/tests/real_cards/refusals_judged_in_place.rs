//! A refusal holds only where what it names could have been offered or asked (#3818). A refused play, cast or activation
//! of a card in a zone fails as proving nothing when no object of that name is there - the permanent still on the stack, the
//! card never there - and a bare `! Bot1.Choose` judged at its player's priority fails as proving nothing when the spell or
//! ability its window put on the stack is still waiting there and nothing before it could have asked a choice of cards.

use cantrip_script::{GameScript, ScriptFailure, run};

/// Bot1 holds a Mountain, a Mox Ruby, Zuran Orb, two Lightning Bolts and two Plains; `actions` from line 16; Bot2 at `life`
/// at the end, starting at `start`.
fn play(actions: &str, start: i32, life: i32) -> Result<(), ScriptFailure> {
    let text = format!(
        "[Bot1 Deck]\nMountain\nMox Ruby\nZuran Orb\nLightning Bolt x2\nPlains x2\nIsland x15\n\n[Bot2 Deck]\nIsland x20\n\n[Life]\nBot2: {start}\n\n[Actions]\n{actions}\n\n[Expect]\nBot2.Life = {life}\n"
    );
    run(&GameScript::parse(&text, "refusals-judged-in-place").unwrap()).map(|_| ())
}

fn failure(actions: &str, life: i32) -> ScriptFailure {
    play(actions, 20, life).expect_err("a refusal that proves nothing")
}

#[test]
fn a_refused_activation_of_a_permanent_still_on_the_stack_proves_nothing() {
    let f = failure("Bot1.Hand.Zuran Orb.Cast\n! Bot1.Battlefield.Zuran Orb.Activate", 20);
    assert!(
        f.message.contains("line 17: ! Bot1.Battlefield.Zuran Orb.Activate proves nothing: no Zuran Orb is on the battlefield: one is on the stack"),
        "{}",
        f.report
    );
}

#[test]
fn the_same_refusal_judged_once_the_permanent_has_resolved_holds() {
    // No land to sacrifice: the Orb's ability is refused for its cost, with the Orb on the battlefield.
    play("Bot1.Hand.Zuran Orb.Cast\nBot1.Pass\n! Bot1.Battlefield.Zuran Orb.Activate", 20, 20).unwrap();
}

#[test]
fn a_refused_cast_from_a_zone_the_card_is_not_in_proves_nothing() {
    let f = failure("! Bot1.Graveyard.Lightning Bolt.Cast(Bot2)", 20);
    assert!(
        f.message.contains("line 16: ! Bot1.Graveyard.Lightning Bolt.Cast(Bot2) proves nothing: no Lightning Bolt is in a graveyard: they are in Bot1's hand (2)"),
        "{}",
        f.report
    );
}

#[test]
fn a_bare_choose_judged_with_the_spell_it_means_still_on_the_stack_proves_nothing() {
    let f = failure("Bot1.Hand.Mountain.Play\nBot1.Battlefield.Mountain.Activate\nBot1.Hand.Lightning Bolt.Cast(Bot2)\n! Bot1.Choose", 17);
    assert!(f.message.contains("line 19: ! Bot1.Choose proves nothing: Lightning Bolt is still on the stack"), "{}", f.report);
}

#[test]
fn a_bare_choose_judged_after_the_spell_resolves_holds() {
    play("Bot1.Hand.Mountain.Play\nBot1.Battlefield.Mountain.Activate\nBot1.Hand.Lightning Bolt.Cast(Bot2)\nBot1.Pass\n! Bot1.Choose", 20, 17).unwrap();
}

#[test]
fn a_bare_choose_after_an_activation_whose_cost_chooses_still_judges_that_cost() {
    // Zuran Orb's "Sacrifice a land" is a cost that chooses (CR 602.2b): the refusal written right after the activation is
    // about that cost, judged as it is paid, though the ability will still be on the stack at the next priority.
    let f = play(
        "Bot1.Hand.Plains.Play\nBot1.Hand.Zuran Orb.Cast\nBot1.Pass\nBot1.Battlefield.Zuran Orb.Activate(Sacrifice: Plains)\n! Bot1.Choose\nBot1.Pass",
        20,
        20,
    )
    .expect_err("the sacrifice is a choice of cards");
    assert!(f.message.contains("line 20 says ! Bot1.Choose, but the player was asked that question"), "{}", f.report);
}

#[test]
fn a_bare_choose_straight_after_a_land_play_whose_trigger_waits_proves_nothing() {
    let text = "[Bot1 Deck]\nBoros Garrison\nPlains x14\n\n[Bot2 Deck]\nIsland x20\n\n[Actions]\nBot1.Hand.Boros Garrison.Play\n! Bot1.Choose\n\n[Expect]\nBot2.Life = 20\n";
    let f = run(&GameScript::parse(text, "refusals-judged-in-place").unwrap()).map(|_| ()).expect_err("the trigger asks as it resolves");
    assert!(f.message.contains("line 10: ! Bot1.Choose proves nothing: Boros Garrison is still on the stack"), "{}", f.report);
}

/// Grizzly Bears enchanted with Curiosity ("whenever enchanted creature deals damage to an opponent, you may draw a card")
/// attack Bot2 at `life` on turn 3; the script ends with `tail`: passes, then `! Bot1.Accept` (line 30 after one pass).
fn curiosity(life: i32, tail: &str) -> ScriptFailure {
    let text = format!(
        "[Bot1 Deck]\nMox Emerald\nMox Jet\nMox Sapphire\nGrizzly Bears\nCuriosity\nIsland x15\n\n[Bot2 Deck]\nIsland x20\n\n[Life]\nBot2: {life}\n\n[Actions]\nBot1.Hand.Mox Emerald.Cast\nBot1.Hand.Mox Jet.Cast\nBot1.Hand.Mox Sapphire.Cast\nBot1.Battlefield.Mox Emerald.Activate\nBot1.Battlefield.Mox Jet.Activate\nBot1.Hand.Grizzly Bears.Cast\nBot1.Pass\nBot1.Battlefield.Mox Sapphire.Activate\nBot1.Hand.Curiosity.Cast(Grizzly Bears)\nBot1.Pass\n[T3 Bot1.DeclareAttackers]\nBot1.Attack(Grizzly Bears > Bot2)\n[T3 Bot1.DeclareBlockers]\n{tail}\n! Bot1.Accept\n\n[Expect]\nBot2.Life = {}\n",
        (life - 2).max(0)
    );
    run(&GameScript::parse(&text, "refusals-judged-in-place").unwrap()).map(|_| ()).expect_err("Curiosity triggers on the damage")
}

#[test]
fn a_bare_refusal_of_a_trigger_the_game_s_end_cut_off_proves_nothing() {
    // The game ends as state-based actions are checked (CR 704.3, 104.4), before Curiosity's trigger is put on the stack: the
    // "may" it would ask was never reached, so the refusal holds for nothing.
    let f = curiosity(2, "Bot1.Pass");
    assert!(f.message.contains("line 30: ! Bot1.Accept proves nothing: the game ended with a triggered ability still to come"), "{}", f.report);
    // The control: with Bot2 alive the trigger goes on the stack, and once it resolves its "may" is asked.
    let f = curiosity(20, "Bot1.Pass\nBot1.Pass\nBot2.Pass");
    assert!(f.message.contains("line 32 says ! Bot1.Accept, but the player was asked that question"), "{}", f.report);
}

#[test]
fn a_bare_refusal_still_waiting_as_the_game_ends_holds() {
    play("Bot1.Hand.Mountain.Play\nBot1.Battlefield.Mountain.Activate\nBot1.Hand.Lightning Bolt.Cast(Bot2)\nBot1.Pass\nBot2.Pass\n! Bot2.Choose", 3, 0).unwrap();
}
