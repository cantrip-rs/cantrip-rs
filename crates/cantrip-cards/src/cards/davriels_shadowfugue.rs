use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player discards two cards and loses 2 life" (CR 701.9a, 119.3): the target chooses the two cards, then loses 2 life.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effects::target_player_discards_cards_and_loses_life::<2, 2>),
    ..oracle::DAVRIELS_SHADOWFUGUE
};
