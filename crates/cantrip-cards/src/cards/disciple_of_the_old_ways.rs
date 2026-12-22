use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{R}"),
            cantrip_mechanics::effects::this_gains_first_strike,
            "{R}: This creature gains first strike until end of turn.",
        ),
    ],
    ..oracle::DISCIPLE_OF_THE_OLD_WAYS
};
