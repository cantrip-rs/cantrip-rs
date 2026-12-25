use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_KICKED_SPELL,
        effects::this_gets_and_gains_menace::<1, 1>,
        "Whenever you cast a spell, if that spell was kicked, this creature gets +1/+1 and gains menace until end of turn.",
    )],
    ..oracle::BLOODSTONE_GOBLIN
};
