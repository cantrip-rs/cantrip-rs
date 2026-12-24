use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, you lose 2 life for each card in your hand" (CR 119.3): the cards are counted as the
/// ability resolves (CR 608.2h), and the loss is one event for all of them.
fn lose_2_life_for_each_card_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = cards_in_hand(g, item.controller) as i32;
    g.lose_life(item.controller, 2 * cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 3), "When this enchantment enters, draw three cards."),
        triggered(
            triggers::YOUR_END_STEP,
            lose_2_life_for_each_card_in_hand,
            "At the beginning of your end step, you lose 2 life for each card in your hand.",
        ),
    ],
    ..oracle::DEMONIC_LORE
};
