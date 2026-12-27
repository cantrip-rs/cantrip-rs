use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, target opponent loses 2 life and you gain 2 life" (CR 119.3, 115.1): the life loss and gain are
/// one effect of the ability, and the gain is for its controller.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_player_loses_n_life_you_gain_n::<2>,
        "When this creature enters, target opponent loses 2 life and you gain 2 life.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::BLOODBORN_SCOUNDRELS
};
