use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
                cost("{5}").and(SACRIFICE_THIS).and(TAP),
                effects::damage_first_target::<3>,
                "{5}, {T}, Sacrifice this creature: It deals 3 damage to any target.",
            )
            .targets(&[targets::ANY]),
    ],
    ..oracle::LIGHTNING_CORE_EXCAVATOR
};
