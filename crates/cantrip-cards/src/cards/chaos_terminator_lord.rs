use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// "Lord of Chaos — At the beginning of combat on your turn, another target creature you control gains double strike until end
/// of turn." (CR 611.2a): the target is chosen when the trigger goes on the stack and cannot be this creature.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        effects::target_gains_double_strike,
        "Lord of Chaos — At the beginning of combat on your turn, another target creature you control gains double strike until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::CHAOS_TERMINATOR_LORD
};
