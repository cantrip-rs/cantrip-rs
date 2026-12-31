use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +2/+2 and has trample." and "Whenever enchanted creature deals damage, you gain that much
/// life." (CR 303.4, 603.2): a triggered ability, not lifelink (the ruling), for the Aura's controller.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::ENCHANTED_CREATURE_DEALS_DAMAGE,
        effects::gain_matched_damage_life,
        "Whenever enchanted creature deals damage, you gain that much life.",
    )
    .damage_amount()
    .sums_per_subject()],
    statics: &[
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2."),
        static_ability(Layer::Ability, attached_object, statics::have_trample, "Enchanted creature has trample."),
    ],
    ..oracle::ARMADILLO_CLOAK
};
