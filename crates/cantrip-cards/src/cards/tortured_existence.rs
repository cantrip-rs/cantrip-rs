use cantrip_api::*;
use cantrip_mechanics::{effects, targets, targets::filters};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}").and(discard(1, filters::creature)),
        effects::return_first_target_to_hand,
        "{B}, Discard a creature card: Return target creature card from your graveyard to your hand.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::TORTURED_EXISTENCE
};
