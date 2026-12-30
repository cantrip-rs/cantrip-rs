use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        SACRIFICE_THIS,
        effects::target_creature_gets::<3, 3>,
        "Sacrifice this enchantment: Target creature gets +3/+3 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::SEAL_OF_STRENGTH
};
