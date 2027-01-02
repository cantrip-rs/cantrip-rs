use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(SACRIFICE_THIS), effects::target_creature_gets::<-4, -4>, "{T}, Sacrifice this creature: Target creature gets -4/-4 until end of turn.")
            .targets(&[targets::CREATURE]),
        ability(sacrifice(1, targets::filters::creature), effects::target_creature_gets::<-1, -1>, "Sacrifice a creature: Target creature gets -1/-1 until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::PHYREXIAN_PLAGUELORD
};
