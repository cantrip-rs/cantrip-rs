use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// When this creature dies, each player mills three cards (CR 700.4, 701.17a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_DIES, effects::each_player_mills::<3>, "When this creature dies, each player mills three cards.")],
    ..oracle::RETURNED_REVELER
};
