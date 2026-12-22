use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target player loses 2 life and you gain 2 life." (CR 119.3)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::target_player_loses_n_life_you_gain_n::<2>,
        "When this creature enters, target player loses 2 life and you gain 2 life.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::BLOODHUNTER_BAT
};
