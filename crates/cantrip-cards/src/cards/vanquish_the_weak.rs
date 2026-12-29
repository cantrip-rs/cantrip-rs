use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with power 3 or less." (CR 115.1, 601.2c, 608.2b, 701.8): the target is judged as it is chosen and again as the spell resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::creature_with_power_at_most::<3>)], effects::destroy_first_target),
    ..oracle::VANQUISH_THE_WEAK
};
