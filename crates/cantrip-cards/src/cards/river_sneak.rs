use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Merfolk you control enters, this creature gets +1/+1 until end of turn" (CR 603.2, 603.6a, 611.2a): the
/// Merfolk is counted when it enters, "another" leaves out River Sneak itself. The bonus wears off at the cleanup step (CR 514.2).
/// "This creature can't be blocked" is the card's keyword (CR 509.1b), which the card data gives.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Merfolk) }>),
        effects::this_gets::<1, 1>,
        "Whenever another Merfolk you control enters, this creature gets +1/+1 until end of turn.",
    )],
    ..oracle::RIVER_SNEAK
};
