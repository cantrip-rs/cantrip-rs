use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target opponent loses 1 life and you gain 1 life." (CR 119.3)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::target_player_loses_n_life_you_gain_n::<1>,
        "When this creature enters, target opponent loses 1 life and you gain 1 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::SKYMARCH_BLOODLETTER
};
