use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, regenerate, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, regenerate::enchanted_creature, "Sacrifice this Aura: Regenerate enchanted creature.")],
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_pt::<0, 2>, "Enchanted creature gets +0/+2.")],
    enchant: Some(targets::CREATURE),
    ..oracle::CARAPACE
};
