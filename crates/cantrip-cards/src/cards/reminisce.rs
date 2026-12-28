use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], library::target_player_shuffles_graveyard_into_library),
    ..oracle::REMINISCE
};
