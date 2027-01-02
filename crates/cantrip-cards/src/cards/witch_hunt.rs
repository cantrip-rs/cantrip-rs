use cantrip_api::*;
use cantrip_mechanics::statics::players_cant_gain_life;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    cant_gain_life: &[players_cant_gain_life],
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, effects::source_deals_to_controller::<4>, "At the beginning of your upkeep, this enchantment deals 4 damage to you."),
        triggered(
            triggers::YOUR_END_STEP,
            effects::target_player_gains_control_of_this,
            "At the beginning of your end step, target opponent chosen at random gains control of this enchantment.",
        )
        .targets(&[targets::OPPONENT.chosen_at_random()]),
    ],
    ..oracle::WITCH_HUNT
};
