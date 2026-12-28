use cantrip_api::*;
use cantrip_mechanics::{effects, raid, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::target_player_mills::<4>,
        "Raid \u{2014} At the beginning of your end step, if you attacked this turn, target opponent mills four cards.",
    )
    .condition(raid::you_attacked_this_turn)
    .targets(&[targets::OPPONENT])],
    ..oracle::NAVIGATORS_RUIN
};
