use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_LEAVES;
use cantrip_oracle as oracle;

/// "You draw two cards and each opponent draws a card" (CR 121.1, 121.2c): every player draws, in turn order from the active
/// player, who is not always the controller.
fn you_draw_two_and_each_opponent_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for player in g.state().apnap().collect::<Vec<_>>() {
        g.draw(player, if player == item.controller { 2 } else { 1 });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_LEAVES,
        you_draw_two_and_each_opponent_draws,
        "When this creature leaves the battlefield, you draw two cards and each opponent draws a card.",
    )],
    ..oracle::CLOCKWORK_FOX
};
