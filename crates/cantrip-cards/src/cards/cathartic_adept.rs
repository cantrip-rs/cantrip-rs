use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::target_player_mills::<1>, "{T}: Target player mills a card.").targets(&[targets::PLAYER])],
    ..oracle::CATHARTIC_ADEPT
};
