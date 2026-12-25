use cantrip_api::*;
use cantrip_mechanics::{target_player_sacrifices_a_creature, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you sacrifice a creature, target opponent sacrifices a creature of their choice." (CR 701.21a, 603.2c, 608.2b): one
/// trigger for each creature of yours sacrificed, however many go together. The opponent chooses among the creatures they control
/// when they control more than one, and has the only one taken without a choice when they control one. Nothing is sacrificed if the
/// target is no longer a legal player when it resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_SACRIFICE_A_CREATURE,
        target_player_sacrifices_a_creature,
        "Whenever you sacrifice a creature, target opponent sacrifices a creature of their choice.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::RUTHLESS_DEATHFANG
};
