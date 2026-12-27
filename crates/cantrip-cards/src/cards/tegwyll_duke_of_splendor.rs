use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Faerie) }>,
        statics::plus_pt::<1, 1>,
        "Other Faeries you control get +1/+1.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_dies::<{ lands::sub(Subtype::Faerie) }>),
        effects::draw_a_card_and_lose_1_life,
        "Whenever another Faerie you control dies, you draw a card and you lose 1 life.",
    )],
    ..oracle::TEGWYLL_DUKE_OF_SPLENDOR
};
