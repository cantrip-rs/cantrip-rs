//! The Book of Vile Darkness's second ability: "{T}, Exile The Book of Vile Darkness and artifacts you control named Eye of
//! Vecna and Hand of Vecna: Create Vecna, a legendary 8/8 black Zombie God creature token with indestructible and all triggered
//! abilities of the exiled cards." Neither other artifact is in the engine yet, so test-only cards have their names
//! (`cantrip_script::run_on`), beside the real cards: each has a triggered ability at its controller's upkeep that shows as a
//! change of life, and the Hand also an activated one, which Vecna must not get.

use std::sync::OnceLock;

use cantrip_api::Game as Rules;
use cantrip_engine::*;
use cantrip_mechanics::triggers;
use cantrip_script::{GameScript, run_on};

/// "You lose 2 life.", which also lets the Book's own ability, once Vecna has it, make a Zombie at the end step.
fn lose_two(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 2);
    Ok(())
}

fn gain_seven(g: &mut dyn Rules, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, 7);
    Ok(())
}

static EYE: CardDef = CardDef {
    name: "Eye of Vecna",
    oracle: true,
    has_cost: true,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[triggered(triggers::YOUR_UPKEEP, lose_two, "At the beginning of your upkeep, you lose 2 life.")],
    ..CardDef::BLANK
};

static HAND: CardDef = CardDef {
    name: "Hand of Vecna",
    oracle: true,
    has_cost: true,
    types: TypeSet::of(&[CardType::Artifact]),
    abilities: &[
        ability(cost("{0}"), gain_seven, "{0}: You gain 7 life."),
        triggered(triggers::YOUR_UPKEEP, gain_seven, "At the beginning of your upkeep, you gain 7 life."),
    ],
    ..CardDef::BLANK
};

fn table() -> &'static CardTable {
    static TABLE: OnceLock<CardTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let real = cantrip_cards::all().into_iter().filter(|c| c.name != EYE.name && c.name != HAND.name);
        CardTable::new(real.chain([&EYE, &HAND]))
    })
}

fn play(name: &str, actions: &str, expect: &str) {
    let text = format!(
        "
[Bot1 Deck]
Black Lotus
The Book of Vile Darkness
Eye of Vecna
Hand of Vecna
Island x26

[Bot2 Deck]
Hand of Vecna
Island x29

[Actions]
Bot1.Hand.Black Lotus.Cast
Bot1.Battlefield.Black Lotus.Activate(Color: Black)
Bot1.Hand.The Book of Vile Darkness.Cast
Bot1.Pass
Bot2.Pass
{actions}
[Expect]
{expect}"
    );
    let script = GameScript::parse(&text, name).unwrap_or_else(|e| panic!("{name}: {e}"));
    if let Err(failure) = run_on(&script, table()) {
        panic!("{name}:\n{}", failure.report);
    }
}

/// The three artifacts are exiled and Vecna comes: at Bot1's next upkeep both abilities trigger (-2 and +7), and as Bot1 lost
/// 2 life that turn the Book's own ability makes a Zombie at the end step.
#[test]
fn vecna_has_the_triggered_abilities_of_all_three_exiled_cards() {
    play(
        "Vecna",
        "Bot1.Hand.Eye of Vecna.Cast
Bot1.Pass
Bot2.Pass
Bot1.Hand.Hand of Vecna.Cast
Bot1.Pass
Bot2.Pass
Bot1.Battlefield.The Book of Vile Darkness.Activate
Bot1.Choose(Eye of Vecna)
Bot1.Choose(Hand of Vecna)
? Exile.Count = 3
? Bot1.Battlefield.Count = 0
Bot1.Pass
Bot2.Pass
? Bot1.Battlefield.Count = 1
? Bot1.Battlefield.Vecna.Power = 8
? Bot1.Battlefield.Vecna.Toughness = 8
? Bot1.Battlefield.Vecna.Colors = Black
? Bot1.Battlefield.Vecna.Types = Creature
? Bot1.Battlefield.Vecna.Supertypes = Legendary
? Bot1.Battlefield.Vecna.Subtypes = God; Zombie
? Bot1.Battlefield.Vecna.Keywords = Indestructible
! Bot1.Battlefield.Vecna.Activate
[T3 Bot1.Main1]
? Bot1.Life = 25
[T4 Bot2.Upkeep]
",
        "Turn = 4
Bot1.Life = 25
Bot1.Battlefield.Zombie Token.Power = 2
Bot1.Battlefield.Count = 2
",
    );
}

/// The cost needs both other artifacts under Bot1's control: with the Eye alone, and Bot2's Hand of Vecna on the battlefield, it
/// can't be paid.
#[test]
fn the_cost_needs_both_artifacts_under_your_control() {
    play(
        "refused",
        "Bot1.Hand.Eye of Vecna.Cast
Bot1.Pass
Bot2.Pass
! Bot1.Battlefield.The Book of Vile Darkness.Activate (Cost: short)
[T2 Bot2.Main1]
Bot2.Hand.Hand of Vecna.Cast
Bot2.Pass
Bot1.Pass
[T3 Bot1.Main1]
! Bot1.Battlefield.The Book of Vile Darkness.Activate (Cost: short)
Bot1.Hand.Hand of Vecna.Cast
Bot1.Pass
Bot2.Pass
Bot1.Battlefield.The Book of Vile Darkness.Activate
Bot1.Choose(Eye of Vecna)
Bot1.Choose(Hand of Vecna)
",
        "Turn = 3
Bot2.Battlefield = Hand of Vecna
Exile.Count = 3
",
    );
}
