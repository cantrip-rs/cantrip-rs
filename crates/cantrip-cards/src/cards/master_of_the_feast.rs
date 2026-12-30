use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, each opponent draws a card." (CR 121.2c, 503.1a): one after another in turn order.
fn each_opponent_draws_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    for player in opponents {
        g.draw(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        each_opponent_draws_a_card,
        "At the beginning of your upkeep, each opponent draws a card.",
    )],
    ..oracle::MASTER_OF_THE_FEAST
};
