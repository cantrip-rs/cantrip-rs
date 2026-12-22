use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{G}"), effects::this_gains_deathtouch, "{2}{G}: This creature gains deathtouch until end of turn."),
    ],
    ..oracle::PESTILENT_WOLF
};
