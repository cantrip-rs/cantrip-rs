use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{G}, {T}: Target creature gets +1/+1 until end of turn." (CR 611.2a).
        ability(cost("{G}, {T}"), effects::target_creature_gets::<1, 1>, "{G}, {T}: Target creature gets +1/+1 until end of turn.")
            .targets(&[targets::CREATURE]),
        // "{U}, {T}: Put target creature you control on top of its owner's library." (CR 400.3).
        ability(cost("{U}, {T}"), effects::put_first_target_on_top_of_library, "{U}, {T}: Put target creature you control on top of its owner's library.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::SUNSCAPE_APPRENTICE
};
