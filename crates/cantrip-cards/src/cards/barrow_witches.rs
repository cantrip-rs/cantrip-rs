use cantrip_api::*;
use cantrip_mechanics::effects::return_first_target_to_hand;
use cantrip_mechanics::{targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target Knight card from your graveyard" (CR 115.1, 205.3): a card in the asker's own graveyard with the Knight subtype.
fn knight_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::subtype_card_in_your_graveyard(q, asker, t, &[Subtype::Knight])
}

/// "When this creature enters, return target Knight card from your graveyard to your hand" (CR 603.1, 400.3): a triggered ability;
/// the target does nothing if the card has left the graveyard by the time it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, return_first_target_to_hand, "When this creature enters, return target Knight card from your graveyard to your hand.")
        .targets(&[target(knight_card_in_your_graveyard)])],
    ..oracle::BARROW_WITCHES
};
