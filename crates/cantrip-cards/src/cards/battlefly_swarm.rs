use cantrip_api::*;
use cantrip_mechanics::effects::this_gains_deathtouch;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(cost("{B}"), this_gains_deathtouch, "{B}: This creature gains deathtouch until end of turn."),
    ],
    ..oracle::BATTLEFLY_SWARM
};
