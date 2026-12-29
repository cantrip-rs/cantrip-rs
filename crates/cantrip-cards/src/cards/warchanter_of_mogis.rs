use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Inspired — Whenever this creature becomes untapped, target creature you control gains intimidate until end of turn" (CR 207.2c,
/// 603.2, 611.2a, 702.13): the target is chosen when the trigger goes on the stack (CR 603.3d) and nothing happens if it is no longer
/// a legal target as it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_BECOMES_UNTAPPED,
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Intimidate]).0 }>,
        "Inspired \u{2014} Whenever this creature becomes untapped, target creature you control gains intimidate until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::WARCHANTER_OF_MOGIS
};
