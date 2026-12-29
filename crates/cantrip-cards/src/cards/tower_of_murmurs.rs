use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{8}").and(TAP), effects::target_player_mills::<8>, "{8}, {T}: Target player mills eight cards.").targets(&[targets::PLAYER])],
    ..oracle::TOWER_OF_MURMURS
};
