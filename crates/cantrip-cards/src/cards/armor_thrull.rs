use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP.and(SACRIFICE_THIS), effects::put_counters_on_target::<{ CounterKind::Plus1Plus2 as usize }, 1>,
        "{T}, Sacrifice this creature: Put a +1/+2 counter on target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::ARMOR_THRULL
};
