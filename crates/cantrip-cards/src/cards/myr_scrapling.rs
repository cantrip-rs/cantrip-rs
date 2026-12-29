use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Put a +1/+1 counter on target creature." (CR 602.2, 701.21a, 122.1a): the same ability as Shambling Shell's.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::plus_one_counter_on_target, "Sacrifice this creature: Put a +1/+1 counter on target creature.")
        .targets(&[targets::CREATURE])],
    ..oracle::MYR_SCRAPLING
};
