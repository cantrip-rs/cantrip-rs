use cantrip_api::*;
use cantrip_mechanics::effects::this_gains_deathtouch;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{G}"), this_gains_deathtouch, "{G}: This creature gains deathtouch until end of turn."),
    ],
    ..oracle::NARNAM_COBRA
};
