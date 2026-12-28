use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Beast enters, you may draw a card." (CR 603.6a, 121.3): any player's Beast, once for each.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_enters::<{ lands::sub(Subtype::Beast) }>),
        effects::may_draw_a_card,
        "Whenever a Beast enters, you may draw a card.",
    )],
    ..oracle::WIREWOOD_SAVAGE
};
