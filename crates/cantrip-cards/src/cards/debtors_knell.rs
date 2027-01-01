use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, put target creature card from a graveyard onto the battlefield under your control."
/// (CR 603.2, 115.1, 110.2a). The {W/B} symbols are the core's (CR 107.4e).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::return_first_target_to_battlefield,
        "At the beginning of your upkeep, put target creature card from a graveyard onto the battlefield under your control.",
    )
    .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])],
    ..oracle::DEBTORS_KNELL
};
