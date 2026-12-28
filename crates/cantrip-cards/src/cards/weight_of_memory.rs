use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Draw three cards. Target player mills three cards." (CR 121.1, 701.17a, 115.1): the controller draws first, then the target mills.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::you_draw_then_target_player_mills::<3, 3>),
    ..oracle::WEIGHT_OF_MEMORY
};
