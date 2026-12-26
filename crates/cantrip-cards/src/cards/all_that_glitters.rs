use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_one_plus_one_per_artifact_and_or_enchantment_you_control, "Enchanted creature gets +1/+1 for each artifact and/or enchantment you control.")],
    ..oracle::ALL_THAT_GLITTERS
};
