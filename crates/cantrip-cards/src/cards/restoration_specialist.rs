use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(SACRIFICE_THIS),
        effects::return_each_target_to_hand,
        "{W}, Sacrifice this creature: Return up to one target artifact card and up to one target enchantment card from your graveyard to your hand.",
    )
    .targets(&[
        targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD.optional(),
        targets::ENCHANTMENT_CARD_IN_YOUR_GRAVEYARD.optional(),
    ])],
    ..oracle::RESTORATION_SPECIALIST
};
