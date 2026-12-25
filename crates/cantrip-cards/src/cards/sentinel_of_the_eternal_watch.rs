use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_OPPONENTS_BEGINNING_OF_COMBAT,
            effects::tap_targets,
            "At the beginning of combat on each opponent's turn, tap target creature that player controls.",
        )
        .targets(&[target(targets::creature_that_player_controls)]),
    ],
    ..oracle::SENTINEL_OF_THE_ETERNAL_WATCH
};
