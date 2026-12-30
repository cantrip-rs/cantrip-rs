use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You draw two cards, then each other player draws a card." (CR 121.1, 121.2c): the controller draws two, then the others
/// draw one each, the active player first and then in turn order.
fn draw_two_then_each_opponent_draws_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    for player in opponents {
        g.draw(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_two_then_each_opponent_draws_one),
    ..oracle::WORDS_OF_WISDOM
};
