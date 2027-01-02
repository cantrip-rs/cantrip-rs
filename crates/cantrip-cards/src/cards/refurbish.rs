use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Refurbish (CR 115.1, 400.3): a sorcery, "Return target artifact card from your graveyard to the battlefield."
pub static CARD: CardDef = CardDef {
    spell: spell(
        &[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD],
        effects::return_first_target_to_battlefield,
    ),
    ..oracle::REFURBISH
};
