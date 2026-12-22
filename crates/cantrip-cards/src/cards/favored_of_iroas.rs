use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Constellation — Whenever an enchantment you control enters, this creature gains double strike until end of turn." (CR 603.6a,
    // 702.4, 611.2a)
    abilities: &[triggered(
        triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
        |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::DoubleStrike),
        "Constellation — Whenever an enchantment you control enters, this creature gains double strike until end of turn.",
    )],
    ..oracle::FAVORED_OF_IROAS
};
