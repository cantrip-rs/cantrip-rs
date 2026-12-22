use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(cost("{3}{B}"), effects::this_gains_deathtouch, "{3}{B}: This creature gains deathtouch until end of turn."),
    ],
    ..oracle::SEARCHLIGHT_GEIST
};
