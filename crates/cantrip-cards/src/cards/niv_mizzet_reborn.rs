use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, triggers};
use cantrip_oracle as oracle;

/// "When Niv-Mizzet enters, reveal the top ten cards of your library. For each color pair, choose a card that's exactly those
/// colors from among them. Put the chosen cards into your hand and the rest on the bottom of your library in a random order."
/// (CR 701.20a, 401.4, 105.2b): each of the ten two-color pairs asks for one revealed card whose colors are exactly that pair - a
/// card of one color, of three or more, or of another pair is no choice for it. A pair with no such card among the revealed asks
/// nothing; the cards chosen go to the hand together, the rest to the bottom of the library (CR 608.2d).
fn reveal_and_choose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = cantrip_mechanics::top_of_library(g, you, 10);
    if revealed.is_empty() {
        return Ok(());
    }
    g.reveal(you, &revealed);
    let mut chosen: Vec<ObjectId> = Vec::new();
    for (i, &first) in Color::ALL.iter().enumerate() {
        for &second in &Color::ALL[i + 1..] {
            let pair = ColorSet::of(first).with(second);
            let candidates: Vec<ObjectId> = revealed.iter().copied().filter(|&card| g.chars(card).colors == pair).collect();
            if candidates.is_empty() {
                continue;
            }
            let pick = choose::select(g, you, item.object, Purpose::PutIntoHand, candidates, select::cards(select::exactly(1)))?;
            chosen.extend(pick);
        }
    }
    if !chosen.is_empty() {
        g.return_to_hand_revealed(&chosen);
    }
    library::rest_to_bottom_in_random_order(g, you, &revealed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        reveal_and_choose,
        "When Niv-Mizzet enters, reveal the top ten cards of your library. For each color pair, choose a card that's exactly those colors from among them. Put the chosen cards into your hand and the rest on the bottom of your library in a random order.",
    )],
    ..oracle::NIV_MIZZET_REBORN
};
