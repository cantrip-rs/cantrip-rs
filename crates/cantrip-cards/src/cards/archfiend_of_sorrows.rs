use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::creatures_your_opponents_control_get::<-2, -2>,
            "When this creature enters, creatures your opponents control get -2/-2 until end of turn.",
        ),
        unearth::ability(mana("{3}{B}{B}"), "Unearth {3}{B}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::ARCHFIEND_OF_SORROWS
};
