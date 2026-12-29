use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You draw two cards and each opponent discards two cards. Each player loses 2 life." (CR 121.1, 701.9a, 119.3): the controller
/// draws first; each opponent, in turn order from the active player, chooses two cards from their hand to discard; then each
/// player loses 2 life together.
fn draw_two_each_opponent_discards_two_each_player_loses_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    cantrip_mechanics::each_discards_cards(g, &opponents, item.object, 2)?;
    effects::each_player_loses_life::<2>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_two_each_opponent_discards_two_each_player_loses_two),
    ..oracle::BAD_DEAL
};
