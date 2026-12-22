use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, target opponent loses 3 life." (CR 119.3): no life is gained.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, effects::target_player_loses_life::<3>, "When this creature enters, target opponent loses 3 life.")
        .targets(&[targets::OPPONENT])],
    ..oracle::PIERCE_STRIDER
};
