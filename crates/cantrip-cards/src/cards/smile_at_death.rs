use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        effects::return_targets_to_battlefield_with_plus_one_counters,
        "At the beginning of your upkeep, return up to two target creature cards with power 2 or less from your graveyard to the battlefield. Put a +1/+1 counter on each of those creatures.",
    )
    .targets(&[targets::CREATURE_CARD_WITH_POWER_2_OR_LESS_IN_YOUR_GRAVEYARD.between(0, 2)])],
    ..oracle::SMILE_AT_DEATH
};
