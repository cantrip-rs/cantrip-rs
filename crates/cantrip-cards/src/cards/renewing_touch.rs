use cantrip_api::*;
use cantrip_mechanics::{library, targets};
use cantrip_oracle as oracle;

/// "Shuffle any number of target creature cards from your graveyard into your library" (CR 701.24a): the shared effect
/// (`library::shuffle_chosen_targets_into_your_library`). Piper's Melody is the same call.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(0, TargetSpec::ANY_NUMBER)], library::shuffle_chosen_targets_into_your_library),
    ..oracle::RENEWING_TOUCH
};
