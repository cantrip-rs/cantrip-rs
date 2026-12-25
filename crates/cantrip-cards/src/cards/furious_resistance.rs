use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target blocking creature gets +3/+0 and gains first strike until end of turn." (CR 611.2a, 613.1f, 509.1): the target must be a
/// blocking creature now (CR 115.1); the first strike lasts the turn (CR 611.2c).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::BLOCKING_CREATURE], effects::target_creature_gets_and_gains_first_strike::<3, 0>),
    ..oracle::FURIOUS_RESISTANCE
};
