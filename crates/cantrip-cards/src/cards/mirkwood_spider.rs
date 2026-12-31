use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch]).0 }>,
        "Whenever this creature attacks, target legendary creature you control gains deathtouch until end of turn.",
    )
    .targets(&[targets::LEGENDARY_CREATURE_YOU_CONTROL])],
    ..oracle::MIRKWOOD_SPIDER
};
