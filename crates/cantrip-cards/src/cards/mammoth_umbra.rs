use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, umbra_armor};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::have_vigilance, "Enchanted creature gets +3/+3 and has vigilance."),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<3, 3>, "Enchanted creature gets +3/+3 and has vigilance.").continues(),
    ],
    replacements: &[umbra_armor::UMBRA_ARMOR],
    ..oracle::MAMMOTH_UMBRA
};
