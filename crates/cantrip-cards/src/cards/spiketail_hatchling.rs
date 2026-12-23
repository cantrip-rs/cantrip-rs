use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Sacrifice this creature: Counter target spell unless its controller pays {1}." (CR 701.21a, 118.12): the sacrifice is the
/// cost, paid whether or not the spell's controller pays.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, effects::counter_first_target_unless_pays::<1>, "Sacrifice this creature: Counter target spell unless its controller pays {1}.")
        .targets(&[targets::SPELL])],
    ..oracle::SPIKETAIL_HATCHLING
};
