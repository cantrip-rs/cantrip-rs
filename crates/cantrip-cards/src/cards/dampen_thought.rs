use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_mills::<4>),
    splice: Some(Splice::onto_arcane(cost("{1}{U}"))),
    ..oracle::DAMPEN_THOUGHT
};
