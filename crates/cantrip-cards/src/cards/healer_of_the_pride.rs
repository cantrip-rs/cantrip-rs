use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::another_creature_you_control_enters),
        |g, item| effects::gain_life(g, item, 2),
        "Whenever another creature you control enters, you gain 2 life.",
    )],
    ..oracle::HEALER_OF_THE_PRIDE
};
