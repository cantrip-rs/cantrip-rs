use cantrip_api::*;
use cantrip_mechanics::{history, targets};
use cantrip_oracle as oracle;

/// "Draw cards equal to the number of cards target opponent discarded this turn." (CR 121.1, 608.2c): the count is read as the
/// spell resolves, so every card that player discarded this turn counts, however it was discarded.
fn draw_as_many_as_target_opponent_discarded(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let discarded = history::cards_discarded_this_turn(g, opponent);
    g.draw(item.controller, discarded);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], draw_as_many_as_target_opponent_discarded),
    ..oracle::DREAM_SALVAGE
};
