use cantrip_api::*;
use cantrip_mechanics::effects::target_player_loses_n_life_you_gain_n;
use cantrip_mechanics::{targets, triggers, warp};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_dies::<{ triggers::types::CREATURE_OR_ARTIFACT }>),
        target_player_loses_n_life_you_gain_n::<1>,
        "Whenever this creature or another creature or artifact you control dies, target opponent loses 1 life and you gain 1 life.",
    )
    .targets(&[targets::OPPONENT])],
    ways: &[warp::way(mana("{B}"), "Warp {B}")],
    end_step_riders: warp::RIDERS,
    delayed: &[warp::EXILE],
    ..oracle::SUSURIAN_VOIDBORN
};
