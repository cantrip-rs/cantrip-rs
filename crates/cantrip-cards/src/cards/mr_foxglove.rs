use cantrip_api::*;
use cantrip_mechanics::{hand, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "Whenever Mr. Foxglove attacks, draw cards equal to the number of cards in defending player's hand minus the number of cards
/// in your hand. If you didn't draw cards this way, you may put a creature card from your hand onto the battlefield." (CR 608.2c)
/// Both hands are counted as the ability resolves, and a difference below 0 is 0 (CR 107.1b). "Didn't draw cards this way" is what
/// happened: a player who couldn't draw any of them (CR 121.3) is asked about the creature card as one with nothing to draw is.
fn draw_the_difference_or_put_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards_in_hand = |g: &dyn Game, player: PlayerId| g.state().zone(Zone::hand(player)).len();
    let theirs = g.defending_player(item.object).map_or(0, |defending| cards_in_hand(g, defending));
    let difference = theirs.saturating_sub(cards_in_hand(g, you));
    let before = g.history().drawn(you);
    g.draw(you, difference as u32);
    if g.history().drawn(you) == before {
        hand::may_put_onto_battlefield(g, you, item.object, |chars: &Chars| chars.is(CardType::Creature))?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        draw_the_difference_or_put_a_creature,
        "Whenever Mr. Foxglove attacks, draw cards equal to the number of cards in defending player's hand minus the number of cards in your hand. If you didn't draw cards this way, you may put a creature card from your hand onto the battlefield.",
    )],
    ..oracle::MR_FOXGLOVE
};
