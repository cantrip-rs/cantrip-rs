use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice a creature: Creatures you control get +1/+1 until end of turn." (CR 611.2c, 701.21a)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::creature),
        effects::creatures_you_control_get::<1, 1>,
        "Sacrifice a creature: Creatures you control get +1/+1 until end of turn.",
    )],
    ..oracle::MAW_OF_THE_OBZEDAT
};
