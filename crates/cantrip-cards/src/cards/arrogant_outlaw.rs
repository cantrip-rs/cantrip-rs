use cantrip_api::*;
use cantrip_mechanics::{effects, history::an_opponent_lost_life, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, if an opponent lost life this turn, each opponent loses 2 life and you gain 2 life." (CR 603.4): the
/// condition is asked as it triggers and again as it resolves; an opponent's loss only ever adds to the turn's history, so it stays true.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::each_opponent_loses_life_you_gain_life::<2>,
        "When this creature enters, if an opponent lost life this turn, each opponent loses 2 life and you gain 2 life.",
    )
    .condition(an_opponent_lost_life)],
    ..oracle::ARROGANT_OUTLAW
};
