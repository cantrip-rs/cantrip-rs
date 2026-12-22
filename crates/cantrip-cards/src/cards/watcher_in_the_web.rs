use cantrip_api::*;
use cantrip_oracle as oracle;

/// "This creature can block an additional seven creatures each combat" (CR 509.1b): eight in all with the one any
/// creature can block.
pub static CARD: CardDef = CardDef {
    abilities: &[block_allowance(7, "This creature can block an additional seven creatures each combat.")],
    ..oracle::WATCHER_IN_THE_WEB
};
