use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{B/G}"), effects::this_gains_deathtouch, "{1}{B/G}: This creature gains deathtouch until end of turn."),
    ],
    ..oracle::RIVETEERS_INITIATE
};
