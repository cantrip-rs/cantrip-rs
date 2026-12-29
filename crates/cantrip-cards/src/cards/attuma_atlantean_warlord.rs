use cantrip_api::*;
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Merfolk) }>,
        plus_pt::<1, 1>,
        "Other Merfolk you control get +1/+1.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, triggers::one_or_more_of_subtype_you_control_attack_a_player::<{ lands::sub(Subtype::Merfolk) }>),
        |g, item| effects::draw(g, item, 1),
        "Whenever one or more Merfolk you control attack a player, draw a card.",
    )
    .once_per_batch()
    .batch_by_data()],
    ..oracle::ATTUMA_ATLANTEAN_WARLORD
};
