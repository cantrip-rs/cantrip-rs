use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_menace, "Enchanted creature gets +2/+2 and has menace."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Enchanted creature gets +2/+2 and has menace.").continues(),
    ],
    attack_rules: &[statics::enchanted_creature_cant_attack_you_or_your_planeswalkers],
    ..oracle::VOW_OF_TORMENT
};
