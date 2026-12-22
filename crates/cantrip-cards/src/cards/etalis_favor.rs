use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, discover, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_YOU_CONTROL),
    abilities: &[triggered(triggers::THIS_ENTERS, discover::discover_n::<3>, "When this Aura enters, discover 3.")],
    statics: &[
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1."),
        static_ability(Layer::Ability, attached_object, statics::have_trample, "Enchanted creature has trample."),
    ],
    ..oracle::ETALIS_FAVOR
};
