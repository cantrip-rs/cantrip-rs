use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}, {T}"), effects::target_player_loses_life::<1>, "{B}, {T}: Target player loses 1 life.").targets(&[targets::PLAYER]),
        ability(cost("{G}, {T}"), effects::target_creature_gets::<1, 1>, "{G}, {T}: Target creature gets +1/+1 until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::THUNDERSCAPE_APPRENTICE
};
