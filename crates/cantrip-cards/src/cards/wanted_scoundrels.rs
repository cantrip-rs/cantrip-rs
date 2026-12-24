use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Target opponent creates two Treasure tokens" (see `tokens::target_player_creates_treasures`): the opponent chosen as the
/// ability was put on the stack creates them, and nothing happens if it is no longer an opponent (CR 603.3d, 608.2b).
fn target_opponent_creates_two_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::target_player_creates_treasures(g, item, 0, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        target_opponent_creates_two_treasures,
        "When this creature dies, target opponent creates two Treasure tokens.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::WANTED_SCOUNDRELS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
