use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{B}"), effects::this_gains_deathtouch, "{2}{B}: This creature gains deathtouch until end of turn."),
    ],
    ..oracle::VECTIS_SILENCERS
};
