use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever this creature or another enchantment you control enters, draw a card." Constellation is an
    // ability word (CR 207.2c); one ability (CR 603.6a, 700.7): this creature whatever it is as it enters, or another
    // permanent that is an enchantment under your control as it entered, once for each that enters.
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        |g, item| effects::draw(g, item, 1),
        "Constellation — Whenever this creature or another enchantment you control enters, draw a card.",
    )],
    ..oracle::EIDOLON_OF_BLOSSOMS
};
