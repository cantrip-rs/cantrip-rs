use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, plus_pt};
use cantrip_mechanics::{attach, manifest, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::ATTACHED_CREATURE_DIES, manifest::controller_manifests, "When enchanted creature dies, manifest the top card of your library.")],
    statics: &[
        static_ability(Layer::PtModify, attach::attached_object, plus_pt::<1, 1>, "Enchanted creature gets +1/+1 and has vigilance."),
        static_ability(Layer::Ability, attach::attached_object, have_vigilance, "Enchanted creature gets +1/+1 and has vigilance."),
    ],
    enchant: Some(targets::CREATURE),
    ..oracle::SOUL_STRIKE_TECHNIQUE
};
