use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{2}{B}{B}: Put a -1/-1 counter on target creature." (CR 602.2, 122.1)
    abilities: &[ability(cost("{2}{B}{B}"), effects::minus_one_counters_on_target::<1>, "{2}{B}{B}: Put a -1/-1 counter on target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::FEVERED_CONVULSIONS
};
