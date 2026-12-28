use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_creature_of_color_you_control_enters::<{ Color::Red as u8 }>),
        effects::this_gets::<1, 0>,
        "Whenever another red creature you control enters, this creature gets +1/+0 until end of turn.",
    )],
    ..oracle::FOUNDRY_STREET_DENIZEN
};
