use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// A Beast entering is any permanent with the type, one that is no creature too, under any player's control (CR 109.2, 603.6a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::of_subtype_enters::<{ lands::sub(Subtype::Beast) }>),
        effects::may_gain_life_amount::<3>,
        "Whenever a Beast enters, you may gain 3 life.",
    )],
    ..oracle::TOTEM_SPEAKER
};
