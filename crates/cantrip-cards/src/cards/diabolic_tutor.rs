use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Search your library for a card, put that card into your hand, then shuffle." (CR 701.23d, 701.23e, 701.24a): identical
/// to Demonic Tutor - exactly one card found while the library holds any, put into the hand unrevealed, the library shuffled.
pub static CARD: CardDef = CardDef { spell: super::demonic_tutor::CARD.spell, ..oracle::DIABOLIC_TUTOR };
