use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{B}").and(TAP), effects::target_player_loses_life::<1>, "{1}{B}, {T}: Target player loses 1 life.")
        .targets(&[targets::PLAYER])],
    ..oracle::ACOLYTE_OF_XATHRID
};
