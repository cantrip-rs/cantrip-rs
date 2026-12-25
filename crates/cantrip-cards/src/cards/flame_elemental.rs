use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{R}, {T}, Sacrifice this creature: It deals damage equal to its power to target creature." The sacrifice is a cost (CR 601.2h),
/// so the damage is its power as it last was on the battlefield (CR 113.7a, 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{R}").and(TAP).and(SACRIFICE_THIS), effects::this_deals_damage_equal_to_its_power_to_first_target, "{R}, {T}, Sacrifice this creature: It deals damage equal to its power to target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::FLAME_ELEMENTAL
};
