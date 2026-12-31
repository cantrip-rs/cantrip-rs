use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // The change of control removes it from combat by itself (CR 506.4), as the reminder text says.
    abilities: &[triggered(
        when_asked(EventMask(EventMask::BLOCKS.0 | EventMask::BECAME_BLOCKED.0), triggers::this_blocks_or_becomes_blocked),
        effects::target_player_gains_control_of_this,
        "Whenever this creature blocks or becomes blocked, target opponent gains control of it. (This removes this creature from combat.)",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::GOBLIN_CADETS
};
