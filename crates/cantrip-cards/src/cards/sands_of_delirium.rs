use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}").and(TAP), effects::target_player_mills_x, "{X}, {T}: Target player mills X cards.")
        .targets(&[targets::PLAYER])],
    ..oracle::SANDS_OF_DELIRIUM
};
