use cantrip_api::*;
use cantrip_mechanics::{effects, flanking};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        flanking::TRIGGER,
        ability(
            cost("{W}{W}"),
            effects::this_gains_first_strike,
            "{W}{W}: This creature gains first strike until end of turn.",
        ),
    ],
    ..oracle::ZHALFIRIN_KNIGHT
};
