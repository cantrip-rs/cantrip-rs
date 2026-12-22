use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}").and(SACRIFICE_THIS), effects::damage_first_target::<2>, "{1}, Sacrifice this creature: It deals 2 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::EMBER_HAULER
};
