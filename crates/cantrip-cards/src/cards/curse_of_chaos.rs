use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a player attacks enchanted player with one or more creatures, that attacking player may discard a card. If the player
/// does, they draw a card." (CR 508.1m, 603.2c, 701.9, 121.1): the attacking player is the trigger's subject, not the Curse's
/// controller, so they choose whether to discard as the ability resolves (CR 608.2d) and draw only if they did. The trigger is
/// batched per attacking player, so it happens once however many creatures they attack with.
fn that_player_may_discard_a_card_to_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    if effects::may_discard(g, player, item.object, select::cards(select::up_to(1)))? {
        g.draw(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::PLAYER_ATTACKS_ENCHANTED_PLAYER,
        that_player_may_discard_a_card_to_draw_a_card,
        "Whenever a player attacks enchanted player with one or more creatures, that attacking player may discard a card. If the player does, they draw a card.",
    )
    .once_per_batch()
    .batch_by_data()],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_CHAOS
};
