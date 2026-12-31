use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::target_player_gains_control_of_this,
            "When this creature enters, target opponent gains control of it.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(
            triggers::YOUR_UPKEEP,
            effects::source_deals_to_controller::<2>,
            "At the beginning of your upkeep, this creature deals 2 damage to you.",
        ),
    ],
    ..oracle::SLEEPER_AGENT
};
