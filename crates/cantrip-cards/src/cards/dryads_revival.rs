use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

/// "Return target card from your graveyard to your hand." (CR 400.7, 608.2b): the card is returned if it is still in your graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CARD_IN_YOUR_GRAVEYARD], effects::return_first_target_to_hand),
    ways: &[flashback::way(cost("{4}{G}"), "Flashback {4}{G}")],
    ..oracle::DRYADS_REVIVAL
};
