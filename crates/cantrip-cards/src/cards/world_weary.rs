use cantrip_api::*;
use cantrip_mechanics::{attach, statics::plus_pt, targets, typecycling};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Enchanted creature gets -4/-4."
    statics: &[static_ability(Layer::PtModify, attach::attached_object, plus_pt::<-4, -4>, "Enchanted creature gets -4/-4.")],
    enchant: Some(targets::CREATURE),
    abilities: &[typecycling::basic_landcycling(mana("{1}{B}"), "Basic landcycling {1}{B}")],
    ..oracle::WORLD_WEARY
};
