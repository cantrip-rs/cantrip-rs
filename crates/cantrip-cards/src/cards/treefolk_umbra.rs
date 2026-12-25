use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, umbra_armor};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<0, 2>, "Enchanted creature gets +0/+2 and assigns combat damage equal to its toughness rather than its power.")],
    // "Assigns combat damage equal to its toughness rather than its power" (CR 510.1a): the Aura's own rule, no ability of the creature.
    damage_by_toughness: &[attach::attached_to_it],
    replacements: &[umbra_armor::UMBRA_ARMOR],
    ..oracle::TREEFOLK_UMBRA
};
