use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{another_nontoken_you_control_enters, CREATURE_TYPE}};
use cantrip_oracle as oracle;

/// "Whenever another nontoken creature you control enters, you may draw a card." (CR 603.2, 121.1): the draw is optional.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_nontoken_you_control_enters::<CREATURE_TYPE>),
        effects::may_draw_a_card,
        "Whenever another nontoken creature you control enters, you may draw a card.",
    )],
    ..oracle::SOUL_OF_THE_HARVEST
};
