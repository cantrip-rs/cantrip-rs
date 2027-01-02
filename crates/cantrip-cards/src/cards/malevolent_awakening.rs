use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}{B}").and(Cost::sacrifice(1, targets::filters::creature)),
        effects::return_first_target_to_hand,
        "{1}{B}{B}, Sacrifice a creature: Return target creature card from your graveyard to your hand.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::MALEVOLENT_AWAKENING
};
