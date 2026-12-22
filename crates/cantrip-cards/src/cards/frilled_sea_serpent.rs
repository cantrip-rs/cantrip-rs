use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{5}{U}{U}"), effects::this_cant_be_blocked_this_turn, "{5}{U}{U}: This creature can't be blocked this turn."),
    ],
    ..oracle::FRILLED_SEA_SERPENT
};
