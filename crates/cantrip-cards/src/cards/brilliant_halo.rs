use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        triggers::THIS_DIES,
        effects::return_what_it_became_to_hand,
        "When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.",
    )],
    statics: &[static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 2>, "Enchanted creature gets +1/+2.")],
    ..oracle::BRILLIANT_HALO
};
