use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "Exile target creature with power 3 or less." (CR 701.13a): the target has power 3 or less as the spell is cast and resolves.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[target(targets::creature_with_power_at_most::<3>)], effects::exile_first_target),
    ..oracle::COMPLETE_DISREGARD
};
