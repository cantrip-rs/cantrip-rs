use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "When this enters, draw a card for each Shrine you control" (CR 121.2, 608.2h): this one included if it is still on the battlefield.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::draw_a_card_for_each_of_subtype_you_control::<{ lands::sub(Subtype::Shrine) }>, "When The Spirit Oasis enters, draw a card for each Shrine you control."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Shrine) }>),
            |g, item| effects::draw(g, item, 1),
            "Whenever another Shrine you control enters, draw a card.",
        ),
    ],
    ..oracle::THE_SPIRIT_OASIS
};
