use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{U}, {T}: Put target creature you control on top of its owner's library." (CR 400.3).
        ability(cost("{U}, {T}"), effects::put_first_target_on_top_of_library, "{U}, {T}: Put target creature you control on top of its owner's library.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        // "{R}, {T}: Target creature gains first strike until end of turn." (CR 702.7, 611.2a).
        ability(cost("{R}, {T}"), effects::first_target_gains_first_strike, "{R}, {T}: Target creature gains first strike until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::NIGHTSCAPE_APPRENTICE
};
