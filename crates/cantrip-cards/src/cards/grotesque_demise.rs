use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Exile target creature with power 3 or less. (CR 701.13a, 608.2b, 208.1)
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_with_power_at_most::<3>)], effects::exile_first_target),
    ..oracle::GROTESQUE_DEMISE
};
