use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return X target creature cards from your graveyard to your hand." (CR 107.3a, 601.2c): X is announced, then X targets.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.counted()], effects::return_each_target_to_hand),
    ..oracle::DEATH_DENIED
};
