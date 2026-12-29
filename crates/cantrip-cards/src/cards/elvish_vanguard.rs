use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Elf enters, put a +1/+1 counter on this creature." (CR 603.6a, 122.1a): an Elf of any player's, not itself.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_enters::<{ lands::sub(Subtype::Elf) }>),
        plus_one_counter_on_this,
        "Whenever another Elf enters, put a +1/+1 counter on this creature.",
    )],
    ..oracle::ELVISH_VANGUARD
};
