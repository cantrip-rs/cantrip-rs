use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}{G}"),
        effects::target_creature_gets_plus_x_x_for_creatures_you_control,
        "{3}{G}: Target creature gets +X/+X until end of turn, where X is the number of creatures you control.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::ELDER_OF_LAURELS
};
