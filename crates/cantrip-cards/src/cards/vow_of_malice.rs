use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets};
use cantrip_oracle as oracle;

const TEXT: &str = "Enchanted creature gets +2/+2, has intimidate, and can't attack you or planeswalkers you control.";

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::have_intimidate, TEXT),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<2, 2>, TEXT).continues(),
    ],
    attack_rules: &[statics::enchanted_creature_cant_attack_you_or_your_planeswalkers],
    enchant: Some(targets::CREATURE),
    ..oracle::VOW_OF_MALICE
};
