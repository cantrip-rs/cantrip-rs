use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::source_deals_to_controller::<2>, "At the beginning of your upkeep, this artifact deals 2 damage to you."),
        ability(sacrifice(1, targets::filters::creature), effects::target_player_gains_control_of_this, "Sacrifice a creature: Target opponent gains control of this artifact.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::JINXED_IDOL
};
