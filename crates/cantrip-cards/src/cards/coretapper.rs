use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, effects::charge_counters_on_target::<1>, "{T}: Put a charge counter on target artifact.")
            .targets(&[targets::ARTIFACT]),
        ability(SACRIFICE_THIS, effects::charge_counters_on_target::<2>, "Sacrifice this creature: Put two charge counters on target artifact.")
            .targets(&[targets::ARTIFACT]),
    ],
    ..oracle::CORETAPPER
};
