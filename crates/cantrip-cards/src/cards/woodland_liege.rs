use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Beast you control enters, draw a card." (CR 603.2, 121.1): a Beast entering under the controller's control draws
/// once; a Beast the controller does not control does not.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_you_control_enters::<{ lands::sub(Subtype::Beast) }>),
        |g, item| effects::draw(g, item, 1),
        "Whenever a Beast you control enters, draw a card.",
    )],
    ..oracle::WOODLAND_LIEGE
};
