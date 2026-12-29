use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "That player loses 2 life and draws two cards." (CR 119.3, 121.2), the player whose upkeep it is.
fn that_player_loses_two_and_draws_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    g.lose_life(player, 2);
    g.draw(player, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        that_player_loses_two_and_draws_two,
        "At the beginning of each player's upkeep, that player loses 2 life and draws two cards.",
    )],
    ..oracle::SEIZAN_PERVERTER_OF_TRUTH
};
