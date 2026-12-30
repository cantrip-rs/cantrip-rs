use cantrip_api::*;
use cantrip_mechanics::{coven, effects, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>,
        "Coven \u{2014} At the beginning of combat on your turn, if you control three or more creatures with different powers, creatures you control gain indestructible until end of turn.",
    )
    // The coven intervening "if" (CR 603.4, 207.2c): asked as combat begins and again as the ability resolves.
    .condition(coven::you_control_asked)],
    ..oracle::STALWART_PATHLIGHTER
};
