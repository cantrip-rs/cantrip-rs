use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player discards three cards" (CR 701.9a): the target chooses the three cards it discards.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards::<3>),
    ..oracle::THREE_TRAGEDIES
};
