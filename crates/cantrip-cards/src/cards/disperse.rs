use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target nonland permanent to its owner's hand." (CR 400.3): a token ceases to exist (CR 111.7), and a
/// permanent under another player's control goes to its owner's hand.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT], effects::return_first_target_to_hand),
    ..oracle::DISPERSE
};
