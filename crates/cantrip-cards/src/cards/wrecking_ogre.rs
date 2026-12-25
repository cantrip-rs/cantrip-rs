use cantrip_api::*;
use cantrip_mechanics::{bloodrush, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[bloodrush::ability(
        mana("{3}{R}{R}"),
        |g, item| effects::target_creature_gets_and_gains(g, item, 3, 3, Keyword::DoubleStrike),
        "Bloodrush \u{2014} {3}{R}{R}, Discard this card: Target attacking creature gets +3/+3 and gains double strike until end of turn.",
    )],
    ..oracle::WRECKING_OGRE
};
