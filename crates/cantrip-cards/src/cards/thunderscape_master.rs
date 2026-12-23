use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{B}{B}, {T}"), effects::target_player_loses_n_life_you_gain_n::<2>, "{B}{B}, {T}: Target player loses 2 life and you gain 2 life.")
            .targets(&[targets::PLAYER]),
        ability(cost("{G}{G}, {T}"), effects::creatures_you_control_get::<2, 2>, "{G}{G}, {T}: Creatures you control get +2/+2 until end of turn."),
    ],
    ..oracle::THUNDERSCAPE_MASTER
};
