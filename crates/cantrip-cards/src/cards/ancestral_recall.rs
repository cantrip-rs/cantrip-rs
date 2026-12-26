use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::first_target_player_draws::<3>),
    ..oracle::ANCESTRAL_RECALL
};
