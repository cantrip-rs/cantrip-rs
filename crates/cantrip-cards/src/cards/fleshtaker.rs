use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You gain 1 life and scry 1" (CR 119.3, 701.22a).
fn gain_one_and_scry_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_life(g, item, 1)?;
    effects::scry_one(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_SACRIFICE_ANOTHER_CREATURE,
            gain_one_and_scry_one,
            "Whenever you sacrifice another creature, you gain 1 life and scry 1.",
        ),
        ability(
            cost("{1}").and(sacrifice(1, targets::filters::another_creature)),
            effects::pump_self::<2, 2>,
            "{1}, Sacrifice another creature: This creature gets +2/+2 until end of turn.",
        ),
    ],
    ..oracle::FLESHTAKER
};
