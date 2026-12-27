use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you proliferate, each opponent loses 2 life and you gain 2 life." One trigger per proliferate (CR 701.34a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_PROLIFERATE,
        effects::each_opponent_loses_life_you_gain_life::<2>,
        "Whenever you proliferate, each opponent loses 2 life and you gain 2 life.",
    )],
    ..oracle::SCHEMING_ASPIRANT
};
