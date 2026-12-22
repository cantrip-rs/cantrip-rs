use cantrip_api::*;
use cantrip_mechanics::dash;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, effects::each_opponent_loses_1_life, "Whenever this creature attacks, each opponent loses 1 life."),
    ],
    statics: &[dash::HASTE],
    ways: &[
        dash::way(mana("{1}{B}"), "Dash {1}{B}"),
    ],
    end_step_riders: dash::RIDERS,
    delayed: &[dash::RETURN],
    ..oracle::MARDU_SHADOWSPEAR
};
