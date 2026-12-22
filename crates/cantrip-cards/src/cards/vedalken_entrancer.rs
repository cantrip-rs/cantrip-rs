use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(TAP),
        effects::target_player_mills::<2>,
        "{U}, {T}: Target player mills two cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::VEDALKEN_ENTRANCER
};
