use cantrip_api::*;
use cantrip_mechanics::{effects, raid, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::AN_OPPONENT_DISCARDS_ABOUT_THE_PLAYER,
            effects::that_player_loses_life::<2>,
            "Whenever an opponent discards a card, that player loses 2 life.",
        ),
        triggered(
            triggers::YOUR_END_STEP,
            effects::target_player_discards::<1>,
            "Raid \u{2014} At the beginning of your end step, if you attacked this turn, target opponent discards a card.",
        )
        .condition(raid::you_attacked_this_turn)
        .targets(&[targets::OPPONENT]),
    ],
    ..oracle::RAIDERS_WAKE
};
