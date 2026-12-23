use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Target opponent draws a card and you draw three cards" (CR 121.2c): the draws are made in turn order from the active player,
/// who is the opponent when this enters on their turn. With the opponent an illegal target nothing happens, your draws
/// included (CR 608.2b).
fn draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| p == item.controller || p == opponent).collect();
    for player in players {
        g.draw(player, if player == opponent { 1 } else { 3 });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, draw, "When this creature enters, target opponent draws a card and you draw three cards.")
        .targets(&[targets::OPPONENT])],
    ..oracle::SPHINX_OF_ENLIGHTENMENT
};
