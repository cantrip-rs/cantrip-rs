use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}"), effects::this_gains_first_strike, "{1}: This creature gains first strike until end of turn."),
    ],
    ..oracle::NOBLE_PANTHER
};
