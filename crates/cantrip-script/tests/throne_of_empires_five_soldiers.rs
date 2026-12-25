//! Throne of Empires's "Create five of those tokens instead if you control artifacts named Crown of Empires and Scepter of
//! Empires." Neither card is in the engine yet, so blank test-only artifacts have their names (`cantrip_script::run_on`),
//! beside the real cards. With both under its controller the Throne makes five Soldiers; with one of them, or with the other
//! under an opponent's control, it makes one.

use std::sync::OnceLock;

use cantrip_engine::*;
use cantrip_script::{GameScript, run_on};

static CROWN: CardDef = CardDef {
    name: "Crown of Empires",
    oracle: true,
    has_cost: true,
    types: TypeSet::of(&[CardType::Artifact]),
    ..CardDef::BLANK
};
static SCEPTER: CardDef = CardDef {
    name: "Scepter of Empires",
    oracle: true,
    has_cost: true,
    types: TypeSet::of(&[CardType::Artifact]),
    ..CardDef::BLANK
};

fn table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let real = cantrip_cards::all().into_iter().filter(|c| c.name != CROWN.name && c.name != SCEPTER.name);
        CardTable::new(real.chain([&CROWN, &SCEPTER]))
    })
}

/// Bot1 has the Throne and `yours`, Bot2 has `theirs`; the Throne is activated on Bot1's turn 3 and makes `soldiers`.
fn play(name: &str, yours: &[&str], theirs: &[&str], soldiers: u32) {
    let casts = |bot: &str, other: &str, cards: &[&str]| {
        cards.iter().map(|c| format!("{bot}.Hand.{c}.Cast\n{bot}.Pass\n{other}.Pass\n")).collect::<String>()
    };
    let text = format!(
        "
[Bot1 Deck]
Sol Ring
Mox Ruby
Mox Jet
Mox Pearl
Throne of Empires
{}
Island x20

[Bot2 Deck]
{}
Island x20

[Actions]
Bot1.Hand.Mox Ruby.Cast
Bot1.Hand.Mox Jet.Cast
Bot1.Hand.Mox Pearl.Cast
Bot1.Battlefield.Mox Ruby.Activate
Bot1.Hand.Sol Ring.Cast
Bot1.Pass
Bot2.Pass
Bot1.Battlefield.Sol Ring.Activate
Bot1.Battlefield.Mox Jet.Activate
Bot1.Battlefield.Mox Pearl.Activate
Bot1.Hand.Throne of Empires.Cast
Bot1.Pass
Bot2.Pass
{}[T2 Bot2.Main1]
{}[T3 Bot1.Main1]
Bot1.Battlefield.Mox Ruby.Activate
Bot1.Battlefield.Throne of Empires.Activate
Bot1.Pass
Bot2.Pass
? Bot1.Battlefield.Soldier Token{}.Power = 1
? Bot1.Battlefield.Soldier Token#{} = (absent)

[Expect]
Turn = 3
",
        yours.join("\n"),
        theirs.join("\n"),
        casts("Bot1", "Bot2", yours),
        casts("Bot2", "Bot1", theirs),
        if soldiers == 1 { String::new() } else { format!("#{soldiers}") },
        soldiers + 1,
    );
    let script = GameScript::parse(&text, name).unwrap_or_else(|e| panic!("{name}: {e}"));
    if let Err(failure) = run_on(&script, table()) {
        panic!("{name}:\n{}", failure.report);
    }
}

#[test]
fn with_both_artifacts_the_throne_makes_five_soldiers() {
    play("both", &["Crown of Empires", "Scepter of Empires"], &[], 5);
}

#[test]
fn with_one_of_the_two_it_makes_one() {
    play("the Crown alone", &["Crown of Empires"], &[], 1);
    play("the Scepter alone", &["Scepter of Empires"], &[], 1);
}

#[test]
fn an_opponents_artifact_does_not_count() {
    play("the opponent has the Scepter", &["Crown of Empires"], &["Scepter of Empires"], 1);
}
