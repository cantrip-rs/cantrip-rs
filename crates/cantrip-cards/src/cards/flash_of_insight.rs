use cantrip_api::*;
use cantrip_mechanics::{flashback, library};
use cantrip_oracle as oracle;

/// "Exile X blue cards from your graveyard" (CR 105.2, 612.2): blue as the card is in the graveyard, the word read through this card's
/// text. Flash of Insight itself can't be one of them: it is on the stack as the cost is paid (CR 601.2a).
fn blue_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

/// "Look at the top X cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order" (CR
/// 107.3, 401.4): X is the one announced, or the number of cards exiled for the flashback cost.
fn take_one_of_the_top_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(g, item.controller, item.object, item.x as usize, (1, 1), false, |_| true, library::Rest::BottomChosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], take_one_of_the_top_x),
    ways: &[flashback::way(cost("{1}{U}").and(measured(&pay::chosen::EXILE_FROM_GRAVEYARD, blue_card)), "Flashback\u{2014}{1}{U}, Exile X blue cards from your graveyard. (You may cast this card from your graveyard for its flashback cost, then exile it. You can't exile Flash of Insight to pay for its own flashback cost.)")],
    ..oracle::FLASH_OF_INSIGHT
};
