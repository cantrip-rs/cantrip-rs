use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, up to two target creatures can't block this turn" (CR 603.1, 509.1b). Haste is a keyword read from
/// the card's characteristics. The targets are chosen as the trigger goes on the stack (CR 603.3d); "up to two" is one slot with
/// zero to two targets (CR 601.2c), and each target still legal on resolution gets the restriction until the cleanup step (CR 514.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::each_target_cant_block_this_turn,
        "When this creature enters, up to two target creatures can't block this turn.",
    )
    .targets(&[targets::CREATURE.between(0, 2)])],
    ..oracle::MARKOV_WARLORD
};
