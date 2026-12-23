use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{5}{B}{B}"),
        effects::return_first_target_to_battlefield_tapped,
        "{5}{B}{B}: Return target creature card from your graveyard to the battlefield tapped.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    ..oracle::GRAVEWAKER
};
