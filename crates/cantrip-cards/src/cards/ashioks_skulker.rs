use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{3}{U}"), effects::this_cant_be_blocked_this_turn, "{3}{U}: This creature can't be blocked this turn."),
    ],
    ..oracle::ASHIOKS_SKULKER
};
