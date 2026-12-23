use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{cards_in_hand, choose};
use cantrip_oracle as oracle;

/// "When this creature enters, choose an opponent. If that player has more cards in hand than you, draw cards equal to the
/// difference" (CR 608.2d): the opponent is chosen as the trigger resolves, not targeted; the hands are compared
/// then too, and no more cards than yours is no difference to draw.
fn choose_an_opponent_and_draw_the_difference(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let candidates: Vec<PlayerId> = g.state().opponents(you).collect();
    let Some(opponent) = choose::player(g, you, item.object, candidates, "has their hand compared with yours", 0)? else {
        return Ok(());
    };
    let difference = cards_in_hand(g, opponent).saturating_sub(cards_in_hand(g, you));
    g.draw(you, difference as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        choose_an_opponent_and_draw_the_difference,
        "When this creature enters, choose an opponent. If that player has more cards in hand than you, draw cards equal to the difference.",
    )],
    ..oracle::SANDSTONE_ORACLE
};
