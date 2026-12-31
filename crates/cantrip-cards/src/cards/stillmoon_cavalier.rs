use cantrip_api::*;
use cantrip_mechanics::{effects, protection};
use cantrip_oracle as oracle;

/// Each {W/B} is paid with {W} or {B} (CR 107.4e).
pub static CARD: CardDef = CardDef {
    statics: &[
        protection::from::<{ Color::White as u8 }>("Protection from white"),
        protection::from::<{ Color::Black as u8 }>("Protection from black"),
    ],
    abilities: &[
        ability(cost("{W/B}"), effects::this_gains_flying, "{W/B}: This creature gains flying until end of turn."),
        ability(cost("{W/B}"), effects::this_gains_first_strike, "{W/B}: This creature gains first strike until end of turn."),
        ability(cost("{W/B}{W/B}"), effects::this_gets::<1, 0>, "{W/B}{W/B}: This creature gets +1/+0 until end of turn."),
    ],
    ..oracle::STILLMOON_CAVALIER
};
