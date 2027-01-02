use cantrip_api::*;
use cantrip_mechanics::{attach, regenerate, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(SACRIFICE_THIS, regenerate::enchanted_creature, "Sacrifice this Aura: Regenerate enchanted creature.")],
    statics: &[static_ability(Layer::Ability, attach::attached_object, statics::have_vigilance, "Enchanted creature has vigilance.")],
    enchant: Some(targets::CREATURE),
    ..oracle::STAMINA
};
