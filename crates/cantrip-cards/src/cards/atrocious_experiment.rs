use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player mills two cards, draws two cards, and loses 2 life." (CR 701.17a, 121.1, 119.3, 608.2b): one sentence, so the
/// mill, the draw and the life loss happen in that order to the target, and nothing happens if it is no longer a legal target.
fn target_player_mills_two_draws_two_and_loses_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.mill(player, 2);
    g.draw(player, 2);
    g.lose_life(player, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], target_player_mills_two_draws_two_and_loses_two),
    ..oracle::ATROCIOUS_EXPERIMENT
};
