use cantrip_api::*;
use cantrip_mechanics::{choose_from_hand, targets};
use cantrip_oracle as oracle;

/// "Target player discards two cards, then draws as many cards as they discarded this way" (CR 701.9a, 121.1, 608.2b): the
/// target, if still legal as the spell resolves, chooses two cards (all of their hand if it holds fewer) and discards them
/// together; they then draw one card for each card actually discarded.
fn target_player_discards_two_then_draws_as_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let chosen = choose_from_hand(g, player, item.object, 2)?;
    let discarded = g.discard_together(&chosen).len();
    g.draw(player, count_u32(discarded));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_discards_two_then_draws_as_many),
    ..oracle::FORGET
};
