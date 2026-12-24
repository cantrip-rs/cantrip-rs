use cantrip_api::*;
use cantrip_mechanics::{effects, flurry};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[flurry::trigger(
        "Whenever you cast your second spell each turn, this creature gets +2/+0 until end of turn and can't be blocked this turn.",
        effects::this_gets_and_cant_be_blocked_this_turn::<2, 0>,
    )],
    ..oracle::INCURSION_SPECIALIST
};
