use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DEALS_COMBAT_DAMAGE;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

// "Whenever this creature deals combat damage, you gain that much life." (CR 510.2, 603.2): combat damage only, the amounts of one
// batch added up for the creature.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_DEALS_COMBAT_DAMAGE,
            effects::gain_matched_damage_life,
            "Whenever this creature deals combat damage, you gain that much life.",
        )
        .sums_per_subject()
        .damage_amount(),
        ability(cost("{1}{R}"), effects::this_gets::<1, 0>, "{1}{R}: This creature gets +1/+0 until end of turn."),
    ],
    ..oracle::SUNHOME_ENFORCER
};
