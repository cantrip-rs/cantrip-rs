use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(SACRIFICE_THIS),
        effects::return_first_target_to_hand,
        "{W}, Sacrifice this creature: Return target artifact card from your graveyard to your hand.",
    )
    .targets(&[targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::SALVAGE_SCOUT
};
