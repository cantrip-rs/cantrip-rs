use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{THIS_ENTERS, THIS_LEAVES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::you_skip_your_next_turns::<1>, "When this creature enters, you skip your next turn."),
        triggered(THIS_LEAVES, effects::take_an_extra_turn, "When this creature leaves the battlefield, you take an extra turn after this one."),
    ],
    ..oracle::WORMFANG_MANTA
};
