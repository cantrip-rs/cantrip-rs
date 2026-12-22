use cantrip_api::*;
use cantrip_mechanics::{blitz, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::creatures_your_opponents_control_get::<-1, -1>, "When this creature enters, creatures your opponents control get -1/-1 until end of turn."),
    ],
    ways: &[blitz::way(mana("{2}{B}"), "Blitz {2}{B}")],
    end_step_riders: blitz::RIDERS,
    delayed: blitz::DELAYED,
    statics: &[blitz::HASTE_AND_DRAW],
    ..oracle::NIGHT_CLUBBER
};
