use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, plus_pt};
use cantrip_mechanics::{attach, targets, triggers};
use cantrip_oracle as oracle;

/// "Enchanted creature gets +1/+1 and has vigilance." (CR 613.6): one effect in two layers.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(triggers::THIS_ENTERS, attach::untap_enchanted, "When this Aura enters, untap enchanted creature.")],
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, have_vigilance, "Enchanted creature gets +1/+1 and has vigilance."),
        static_ability(Layer::PtModify, attach::attached_object, plus_pt::<1, 1>, "Enchanted creature gets +1/+1 and has vigilance.").continues(),
    ],
    ..oracle::TRICLOPEAN_SIGHT
};
