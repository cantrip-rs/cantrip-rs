use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player discards two cards" (CR 701.9a): the target chooses the two cards it discards.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards::<2>),
    ..oracle::WAKING_NIGHTMARE
};
