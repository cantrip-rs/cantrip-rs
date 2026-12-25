use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{T}, Sacrifice this creature: It deals damage equal to its power to any target." The sacrifice is a cost (CR 601.2h), so the
/// creature is gone when this resolves and deals damage equal to the power it last had on the battlefield (CR 113.7a, 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP.and(SACRIFICE_THIS), effects::this_deals_damage_equal_to_its_power_to_first_target, "{T}, Sacrifice this creature: It deals damage equal to its power to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::GHITU_FIRE_EATER
};
