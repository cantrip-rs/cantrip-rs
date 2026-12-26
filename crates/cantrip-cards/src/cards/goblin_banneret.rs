use cantrip_api::*;
use cantrip_mechanics::{effects, mentor};
use cantrip_oracle as oracle;

/// Mentor, and "{1}{R}: This creature gets +2/+0 until end of turn" (CR 611.2a, 613.4c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mentor::MENTOR,
        ability(cost("{1}{R}"), effects::this_gets::<2, 0>, "{1}{R}: This creature gets +2/+0 until end of turn."),
    ],
    ..oracle::GOBLIN_BANNERET
};
