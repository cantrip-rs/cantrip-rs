use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards::<2>),
    ..oracle::MIND_ROT
};
