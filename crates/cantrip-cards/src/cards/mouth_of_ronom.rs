use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{4}{S}").and(TAP).and(SACRIFICE_THIS), effects::damage_first_target::<4>, "{4}{S}, {T}, Sacrifice this land: It deals 4 damage to target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::MOUTH_OF_RONOM
};
