use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::target_creature_gets::<0, 4>,
        "Sacrifice this creature: Target creature gets +0/+4 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SHIELD_MATE
};
