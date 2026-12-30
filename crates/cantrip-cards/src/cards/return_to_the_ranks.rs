use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return X target creature cards with mana value 2 or less from your graveyard to the battlefield" (CR 107.3a, 601.2c): X targets,
/// as many as X announced; the cards still legal enter together under your control (CR 110.2a, 101.4).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_WITH_MANA_VALUE_2_OR_LESS_IN_YOUR_GRAVEYARD.counted()], effects::return_targets_to_battlefield),
    ..oracle::RETURN_TO_THE_RANKS
};
