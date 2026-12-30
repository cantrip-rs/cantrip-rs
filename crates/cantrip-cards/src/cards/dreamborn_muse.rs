use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each player's upkeep, that player mills X cards, where X is the number of cards in their hand." X is
/// counted as the trigger resolves (CR 603.2, 608.2h). The player is the one whose upkeep began (`StackItem::subject`).
fn that_player_mills_cards_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let count = cards_in_hand(g, player) as u32;
    g.mill(player, count);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        that_player_mills_cards_in_hand,
        "At the beginning of each player's upkeep, that player mills X cards, where X is the number of cards in their hand.",
    )],
    ..oracle::DREAMBORN_MUSE
};
