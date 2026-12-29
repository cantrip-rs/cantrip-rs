use cantrip_api::*;
use cantrip_mechanics::{devotion, library::{search_to_hand, Find}, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, search your library for a card with mana value less than or equal to your devotion to black, reveal it,
/// put it into your hand, then shuffle. You lose 3 life." The devotion is counted as the trigger resolves (the rulings), Grim Servant
/// itself included if it is still on the battlefield; a card with {X} in its cost has mana value 0 there (CR 202.3e). The life is lost
/// after the search, as the second sentence, whatever was found (CR 701.23, 119.3).
fn search_for_a_card_up_to_your_devotion_to_black(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let devotion_to_black = devotion::devotion(g, item.controller, g.words(item.object).color(Color::Black));
    search_to_hand(g, item.controller, item.object, Find::ONE.revealed(), move |q, c| q.mana_value(c) <= devotion_to_black)?;
    g.end_sentence();
    g.lose_life(item.controller, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        search_for_a_card_up_to_your_devotion_to_black,
        "When this creature enters, search your library for a card with mana value less than or equal to your devotion to black, reveal it, put it into your hand, then shuffle. You lose 3 life.",
    )],
    ..oracle::GRIM_SERVANT
};
