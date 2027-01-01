use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::Ability, attached_object, statics::have_reach, "Enchanted creature has reach.")],
    abilities: &[ability(cost("{G}"), effects::return_this_to_hand, "{G}: Return this Aura to its owner's hand.")],
    ..oracle::WHIP_SILK
};
