use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::triggers::ATTACHED_CREATURE_DIES;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<2, 1>, "Enchanted creature gets +2/+1.")],
    abilities: &[triggered(ATTACHED_CREATURE_DIES, tokens::create_two_treasures, "When enchanted creature dies, create two Treasure tokens.")],
    ..oracle::MOST_WANTED
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
