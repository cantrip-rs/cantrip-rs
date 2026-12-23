use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, umbra_armor};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<0, 4>, "Enchanted creature gets +0/+4.")],
    replacements: &[umbra_armor::UMBRA_ARMOR],
    ..oracle::ELAND_UMBRA
};
