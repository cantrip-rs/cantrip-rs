use cantrip_api::*;
use cantrip_mechanics::{effects, flanking};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        flanking::TRIGGER,
        ability(
            cost("{R}{R}"),
            effects::this_gains_first_strike,
            "{R}{R}: This creature gains first strike until end of turn.",
        ),
    ],
    ..oracle::BURNING_SHIELD_ASKARI
};
