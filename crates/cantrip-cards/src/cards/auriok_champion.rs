use cantrip_api::*;
use cantrip_mechanics::{effects::may_gain_1_life, protection, triggers::ANOTHER_CREATURE_ENTERS};
use cantrip_oracle as oracle;

/// "Protection from black and from red" (CR 702.16a): one static per color, as Akroma, Angel of Wrath prints its colors. "Whenever
/// another creature enters, you may gain 1 life" (CR 603.2c): as Souls' Attendant, any player's creature, not this one's entering.
pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::Black as u8 }>("Protection from black"),
        protection::from::<{ Color::Red as u8 }>("Protection from red"),
    ],
    abilities: &[triggered(ANOTHER_CREATURE_ENTERS, may_gain_1_life, "Whenever another creature enters, you may gain 1 life.")],
    ..oracle::AURIOK_CHAMPION
};
