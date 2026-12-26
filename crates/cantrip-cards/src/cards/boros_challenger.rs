use cantrip_api::*;
use cantrip_mechanics::{effects, mentor};
use cantrip_oracle as oracle;

/// Mentor, and "{2}{R}{W}: This creature gets +1/+1 until end of turn" (CR 611.2a, 613.4c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mentor::MENTOR,
        ability(cost("{2}{R}{W}"), effects::this_gets::<1, 1>, "{2}{R}{W}: This creature gets +1/+1 until end of turn."),
    ],
    ..oracle::BOROS_CHALLENGER
};
