use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, choose, effects, triggers};
use cantrip_oracle as oracle;

/// "You draw a card and you lose 1 life. Then if you have eleven or more cards in your hand, you may cast an instant or sorcery spell
/// from your hand without paying its mana cost" (CR 608.2c, 118.9): the hand is counted once the card is drawn.
fn draw_lose_then_cast_with_eleven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    effects::draw(g, item, 1)?;
    g.lose_life(you, 1);
    g.end_sentence();
    if cards_in_hand(g, you) >= 11 {
        choose::may_cast_instant_or_sorcery_from_hand_free(g, item)?;
    }
    Ok(())
}

/// "Partner—Friends forever" (CR 702.124i) only lets a deck have two commanders: it does nothing in play.
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::MaximumHandSize(Some(11))],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        draw_lose_then_cast_with_eleven,
        "Whenever Cecily, Haunted Mage attacks, you draw a card and you lose 1 life. Then if you have eleven or more cards in your hand, you may cast an instant or sorcery spell from your hand without paying its mana cost.",
    )],
    ..oracle::CECILY_HAUNTED_MAGE
};
