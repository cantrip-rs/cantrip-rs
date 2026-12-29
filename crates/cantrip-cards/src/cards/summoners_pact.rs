use cantrip_api::*;
use cantrip_mechanics::{delayed, library, select};
use cantrip_oracle as oracle;

/// "Search your library for a green creature card, reveal it, put it into your hand, then shuffle." (CR 701.23, 701.20a), then
/// the payment (`delayed::at_your_next_upkeep`), owed whatever was found. "Green" is read through this card's text (CR 612.2).
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::creature_cards(select::up_to(1)).with(select::of_printed_color(Color::Green)).called("green creature");
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    g.end_sentence();
    delayed::at_your_next_upkeep(g, item);
    Ok(())
}

/// "Pay {2}{G}{G}. If you don't, you lose the game."
fn pay_or_lose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    delayed::pay_or_lose_the_game(g, item, cost("{2}{G}{G}"))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search),
    delayed: &[delayed_trigger(pay_or_lose, "At the beginning of your next upkeep, pay {2}{G}{G}. If you don't, you lose the game.")],
    ..oracle::SUMMONERS_PACT
};
