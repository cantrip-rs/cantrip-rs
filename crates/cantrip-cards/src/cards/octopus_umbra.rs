use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers, umbra_armor};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(triggers::THIS_ATTACKS, effects::may_tap_first_target, "Whenever this creature attacks, you may tap target creature with power 8 or less.")
        .targets(&[target(targets::creature_with_power_at_most::<8>)])],
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::grant_delayed_ability, "Enchanted creature has base power and toughness 8/8 and has \"Whenever this creature attacks, you may tap target creature with power 8 or less.\""),
        static_ability(Layer::PtSet, attach::attached_object, statics::base_pt::<8, 8>, "Enchanted creature has base power and toughness 8/8 and has \"Whenever this creature attacks, you may tap target creature with power 8 or less.\"").continues(),
    ],
    replacements: &[umbra_armor::UMBRA_ARMOR],
    ..oracle::OCTOPUS_UMBRA
};
