use cantrip_api::*;
use cantrip_mechanics::{targets, top_of_library};
use cantrip_oracle as oracle;

/// "Target player reveals the top card of their library." (CR 701.20a): shown to every player, and it stays on top (CR 701.20b).
fn target_player_reveals_top_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let top = top_of_library(g, player, 1);
    g.reveal(player, &top);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{U}"), target_player_reveals_top_card, "{1}{U}: Target player reveals the top card of their library.")
        .targets(&[targets::PLAYER])],
    ..oracle::AVEN_WINDREADER
};
