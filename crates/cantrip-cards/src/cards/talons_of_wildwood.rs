use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, effects, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_trample, "Enchanted creature gets +1/+1 and has trample."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1 and has trample.").continues(),
    ],
    abilities: &[ability(cost("{2}{G}"), effects::return_this_to_hand, "{2}{G}: Return this card from your graveyard to your hand.").from(ZoneKind::Graveyard)],
    ..oracle::TALONS_OF_WILDWOOD
};
