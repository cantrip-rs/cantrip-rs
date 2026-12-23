use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

/// "Shuffle any number of cards from your hand into your library, then draw that many cards." (CR 701.24a, 121.1): any number is
/// chosen, none included, and the library is shuffled even then (CR 701.24d). As many cards are drawn as moved, wherever each
/// ended up (`moved_this_way`): a commander put into the command zone instead (CR 903.9b) too.
fn shuffle_cards_from_hand_then_draw_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let who = item.controller;
    let hand = g.state().zone(Zone::hand(who)).to_vec();
    let cards = choose::select(g, who, item.object, Purpose::PutOnLibrary, hand, select::cards(select::ANY_NUMBER))?;
    if cards.is_empty() {
        g.shuffle(who);
        return Ok(());
    }
    let shuffled_in = effects::moved_this_way(g, &cards, |g| {
        g.put_into_library(&cards, LibraryPlace::ShuffledIn);
    });
    g.end_sentence();
    effects::draw(g, item, shuffled_in.len() as u32)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}, {T}").and(SACRIFICE_THIS),
        shuffle_cards_from_hand_then_draw_that_many,
        "{2}, {T}, Sacrifice this artifact: Shuffle any number of cards from your hand into your library, then draw that many cards.",
    )],
    ..oracle::CREDIT_VOUCHER
};
