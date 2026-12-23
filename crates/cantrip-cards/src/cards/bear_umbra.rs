use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers, umbra_armor};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    delayed: &[triggered(triggers::THIS_ATTACKS, effects::untap_all_lands_you_control, "Whenever this creature attacks, untap all lands you control.")],
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::grant_delayed_ability, "Enchanted creature gets +2/+2 and has \"Whenever this creature attacks, untap all lands you control.\""),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2 and has \"Whenever this creature attacks, untap all lands you control.\"").continues(),
    ],
    replacements: &[umbra_armor::UMBRA_ARMOR],
    ..oracle::BEAR_UMBRA
};
