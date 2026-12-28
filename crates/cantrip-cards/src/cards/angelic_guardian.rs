use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_ATTACKS,
        effects::they_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>,
        "Whenever one or more creatures you control attack, they gain indestructible until end of turn.",
    )
    .once_per_batch()],
    ..oracle::ANGELIC_GUARDIAN
};
