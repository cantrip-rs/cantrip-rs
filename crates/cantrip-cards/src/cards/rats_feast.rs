use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "X target cards from a single graveyard" (CR 115.1, 601.2c): X is announced first, and every card chosen lies in one graveyard.
    spell: spell(&[targets::CARD_IN_A_GRAVEYARD.counted().together(targets::IN_A_SINGLE_GRAVEYARD)], effects::exile_targets),
    ..oracle::RATS_FEAST
};
