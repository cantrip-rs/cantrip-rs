use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Sage's Knowledge (CR 115.1, 400.3): a sorcery, "Return target sorcery card from your graveyard to your hand."
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::SORCERY_CARD_IN_YOUR_GRAVEYARD],
        effects::return_first_target_to_hand,
    ),
    ..oracle::SAGES_KNOWLEDGE
};
