use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, regenerate, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(sacrifice(1, targets::filters::creature), regenerate::enchanted_creature, "Sacrifice a creature: Regenerate enchanted creature.")],
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1.")],
    enchant: Some(targets::CREATURE),
    ..oracle::DARK_PRIVILEGE
};
