use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of enchanted player's upkeep, that player mills two cards." (CR 503.1a, 701.17): the player the trigger is about.
fn enchanted_player_mills_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.mill(player, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTED_PLAYERS_UPKEEP,
        enchanted_player_mills_two,
        "At the beginning of enchanted player's upkeep, that player mills two cards.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_THE_BLOODY_TOME
};
