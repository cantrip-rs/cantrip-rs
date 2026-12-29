use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}"), effects::target_player_mills::<3>, "{3}: Target player mills three cards.").targets(&[targets::PLAYER])],
    ..oracle::AMBASSADOR_LAQUATUS
};
