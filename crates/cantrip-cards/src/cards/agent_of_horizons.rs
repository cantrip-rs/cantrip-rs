use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{U}"), effects::this_cant_be_blocked_this_turn, "{2}{U}: This creature can't be blocked this turn."),
    ],
    ..oracle::AGENT_OF_HORIZONS
};
