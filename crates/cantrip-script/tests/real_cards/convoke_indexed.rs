//! A `Convoke:` list names what it taps as a target names an object: `Ornithopter#2` is the second Ornithopter its
//! controller has on the battlefield, in the order the dump lists them (`Bot1.Battlefield.Ornithopter#2.Tapped`), and an
//! index that names nothing the payment may tap fails the line, saying what it may tap.

use cantrip_script::{GameScript, ScriptFailure, run};

/// Two Mox Pearls, a Mox Ruby and two Ornithopters (lines 14 to 23, each resolved), the Moxen `moxen` taps (lines 24 on),
/// then Clever Concealment ({2}{W}{W}, convoke) cast with `convoke` - line 27 after three Moxen - and no target; `expect`
/// the end state.
fn concealment(convoke: &str, moxen: &str, expect: &str) -> Result<(), ScriptFailure> {
    let text = format!(
        "[Bot1 Deck]\nMox Pearl\nMox Pearl\nMox Ruby\nOrnithopter\nOrnithopter\nClever Concealment\nPlains x14\n\n[Bot2 Deck]\nIsland x20\n\n[Actions]\nBot1.Hand.Mox Pearl.Cast\nBot1.Pass\nBot1.Hand.Mox Pearl.Cast\nBot1.Pass\nBot1.Hand.Mox Ruby.Cast\nBot1.Pass\nBot1.Hand.Ornithopter.Cast\nBot1.Pass\nBot1.Hand.Ornithopter.Cast\nBot1.Pass\n{moxen}\nBot1.Hand.Clever Concealment.Cast(Convoke: {convoke})\nBot1.Target()\nBot1.Pass\nBot2.Pass\n\n[Expect]\n{expect}\n"
    );
    run(&GameScript::parse(&text, "convoke-indexed").unwrap()).map(|_| ())
}

const THREE_MOXEN: &str = "Bot1.Battlefield.Mox Pearl.Activate\nBot1.Battlefield.Mox Pearl.Activate\nBot1.Battlefield.Mox Ruby.Activate";
const TWO_PEARLS: &str = "Bot1.Battlefield.Mox Pearl.Activate\nBot1.Battlefield.Mox Pearl.Activate";

#[test]
fn an_index_taps_that_one_of_two_same_named_creatures() {
    concealment(
        "Ornithopter#2",
        THREE_MOXEN,
        "Bot1.Graveyard = Clever Concealment\nBot1.Battlefield.Ornithopter#1.Tapped = false\nBot1.Battlefield.Ornithopter#2.Tapped = true",
    )
    .unwrap();
    concealment(
        "Ornithopter#1",
        THREE_MOXEN,
        "Bot1.Graveyard = Clever Concealment\nBot1.Battlefield.Ornithopter#1.Tapped = true\nBot1.Battlefield.Ornithopter#2.Tapped = false",
    )
    .unwrap();
}

#[test]
fn indexed_and_bare_names_tap_both() {
    concealment(
        "Ornithopter#2, Ornithopter",
        TWO_PEARLS,
        "Bot1.Graveyard = Clever Concealment\nBot1.Battlefield.Ornithopter#1.Tapped = true\nBot1.Battlefield.Ornithopter#2.Tapped = true",
    )
    .unwrap();
}

#[test]
fn an_index_past_the_creatures_of_that_name_fails_its_line() {
    let f = concealment("Ornithopter#3", THREE_MOXEN, "Bot1.Graveyard = Clever Concealment").expect_err("no third Ornithopter");
    assert!(
        f.message.contains("line 27: Bot1.Hand.Clever Concealment.Cast(Convoke: Ornithopter#3): Convoke: Ornithopter#3 names nothing to tap: Bot1 has 2 Ornithopter on the battlefield, numbered #1 to #2 in the order the dump lists them, and #3 is none of them; the payment may tap Ornithopter#1, Ornithopter#2"),
        "{}",
        f.report
    );
}

#[test]
fn an_index_naming_a_creature_already_tapped_fails_its_line() {
    let f = concealment("Ornithopter#1, Ornithopter#1", TWO_PEARLS, "Bot1.Graveyard = Clever Concealment").expect_err("the first Ornithopter twice");
    assert!(
        f.message.contains("Convoke: Ornithopter#1 names nothing to tap: Bot1 has 2 Ornithopter on the battlefield, numbered #1 to #2 in the order the dump lists them, and #1 is not among what the payment may tap; the payment may tap Ornithopter#2"),
        "{}",
        f.report
    );
}
