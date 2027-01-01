use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics::plus_pt, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, 3>, "Enchanted creature gets +1/+3.")],
    abilities: &[ability(cost("{W}"), effects::return_this_to_hand, "{W}: Return this Aura to its owner's hand.")],
    ..oracle::CONVICTION
};
