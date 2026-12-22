use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}"), effects::this_gains_flying, "{2}: This creature gains flying until end of turn."),
        ability(cost("{2}"), effects::this_gains_first_strike, "{2}: This creature gains first strike until end of turn."),
    ],
    ..oracle::MANTIS_ENGINE
};
