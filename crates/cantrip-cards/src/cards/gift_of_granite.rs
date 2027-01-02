use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

/// "Flash. Enchant creature. Enchanted creature gets +0/+2."
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_pt::<0, 2>, "Enchanted creature gets +0/+2.")],
    ..oracle::GIFT_OF_GRANITE
};
