use cantrip_api::*;
use cantrip_mechanics::{attach::{attached_object, return_this_aura_card_to_hand}, lands, statics, targets, triggers::ATTACHED_CREATURE_DIES_ABOUT_IT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(ATTACHED_CREATURE_DIES_ABOUT_IT, return_this_aura_card_to_hand, "When enchanted creature dies, return this card to its owner's hand.")],
    statics: &[
        static_ability(Layer::Type, attached_object, statics::also_a::<{ lands::sub(Subtype::Angel) }>, "Enchanted creature gets +4/+4, has flying and first strike, and is an Angel in addition to its other types."),
        static_ability(Layer::Ability, attached_object, statics::have_flying_and_first_strike, "Enchanted creature gets +4/+4, has flying and first strike, and is an Angel in addition to its other types.").continues(),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<4, 4>, "Enchanted creature gets +4/+4, has flying and first strike, and is an Angel in addition to its other types.").continues(),
    ],
    ..oracle::ANGELIC_DESTINY
};
