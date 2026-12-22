use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{G}"), effects::this_gains_reach, "{G}: This creature gains reach until end of turn."),
    ],
    ..oracle::WALL_OF_TANGLECORD
};
