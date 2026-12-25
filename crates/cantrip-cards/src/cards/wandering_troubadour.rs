use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_END_STEP, effects::venture_into_the_dungeon, "At the beginning of your end step, if you had a land enter the battlefield under your control this turn, venture into the dungeon.")
            .condition(|q, asker| history::land_entered_under_control_this_turn(q.history(), asker.controller)),
    ],
    ..oracle::WANDERING_TROUBADOUR
};
