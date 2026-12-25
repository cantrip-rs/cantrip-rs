use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{B}: This creature gets +1/+1 until end of turn." and "{R}, Sacrifice this creature: It deals damage equal to its power to target
/// creature." The sacrifice is a cost (CR 601.2h), so the damage is its power as it last was on the battlefield (CR 113.7a, 608.2h),
/// pumps included.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}"), effects::this_gets::<1, 1>, "{B}: This creature gets +1/+1 until end of turn."),
        ability(cost("{R}").and(SACRIFICE_THIS), effects::this_deals_damage_equal_to_its_power_to_first_target, "{R}, Sacrifice this creature: It deals damage equal to its power to target creature.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::CINDER_SHADE
};
