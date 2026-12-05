use cantrip_api::*;
use cantrip_mechanics::effects::that_creature_deals_damage_equal_to_its_power_to_first_target;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::CREATURE_YOU_CONTROL_ENTERS;
use cantrip_oracle as oracle;

/// "Whenever a creature you control enters, it deals damage equal to its power to any target." The enchantment is the
/// ability's source, so it is what a target's protection is checked against; the entered creature deals the damage, with
/// its power as it resolves or as it last existed on the battlefield (rulings 2011-09-22; CR 113.7a, 608.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        CREATURE_YOU_CONTROL_ENTERS,
        that_creature_deals_damage_equal_to_its_power_to_first_target,
        "Whenever a creature you control enters, it deals damage equal to its power to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::WARSTORM_SURGE
};
