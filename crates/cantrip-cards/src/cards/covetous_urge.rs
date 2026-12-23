use cantrip_api::*;
use cantrip_mechanics::{hand::exile_nonland_from_revealed_hand_or_graveyard_may_cast, targets};
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You choose a nonland card from that player's graveyard or hand and exile it. You may cast
/// that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that spell"
/// (CR 701.20a, 609.4b). Psychic Intrusion prints the same.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], exile_nonland_from_revealed_hand_or_graveyard_may_cast),
    ..oracle::COVETOUS_URGE
};
