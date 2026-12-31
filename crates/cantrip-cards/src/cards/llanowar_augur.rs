use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::target_creature_gets_and_gains_trample::<3, 3>,
        "Sacrifice this creature: Target creature gets +3/+3 and gains trample until end of turn. Activate only during your upkeep.",
    )
    .targets(&[targets::CREATURE])
    .condition(cantrip_mechanics::your_upkeep)],
    ..oracle::LLANOWAR_AUGUR
};
