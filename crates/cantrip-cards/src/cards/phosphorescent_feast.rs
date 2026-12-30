use cantrip_api::*;
use cantrip_mechanics::{choose, select};
use cantrip_oracle as oracle;

/// "Chroma — Reveal any number of cards in your hand. You gain 2 life for each green mana symbol in those cards' mana costs." (CR
/// 701.20a, 608.2d, 202.2, 119.3): the cards chosen from the whole hand are revealed, as the spell resolves; the choice is over the
/// whole hand, so it tells the other players nothing of what is in it (CR 400.2). Each green mana symbol (hybrid and Phyrexian ones
/// among them, CR 202.2) in their mana costs gains its controller 2 life, and no card revealed gains none. Green is read through the
/// words of the spell's text (CR 612.2).
fn reveal_cards_gain_two_per_green_symbol(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let green = g.words(item.object).color(Color::Green);
    let rule = select::cards(select::ANY_NUMBER).called("card");
    let revealed = choose::select(g, item.controller, item.object, Purpose::Reveal, hand, rule)?;
    g.reveal(item.controller, &revealed);
    let symbols: u32 = revealed.iter().map(|&card| g.mana_symbols(card, green)).sum();
    g.gain_life(item.controller, 2 * symbols as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], reveal_cards_gain_two_per_green_symbol),
    ..oracle::PHOSPHORESCENT_FEAST
};
