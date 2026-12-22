use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(SACRIFICE_THIS),
        effects::return_first_target_to_hand,
        "{2}{B}, Sacrifice this creature: Return target creature card from your graveyard to your hand.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::CORPSE_HAULER
};
