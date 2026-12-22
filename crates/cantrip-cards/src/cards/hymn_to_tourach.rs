use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards_at_random::<2>),
    ..oracle::HYMN_TO_TOURACH
};
