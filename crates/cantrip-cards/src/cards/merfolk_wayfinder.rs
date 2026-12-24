use cantrip_api::*;
use cantrip_mechanics::{library, top_of_library, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, reveal the top three cards of your library. Put all Island cards revealed this way into your hand and
/// the rest on the bottom of your library in any order." (CR 701.20a, 401.4, 608.2c): the three are revealed together; every Island card
/// among them (basic or nonbasic, CR 205.3i) goes to hand with no choice, and the rest go to the bottom in the order the controller
/// arranges them (`ask_library_order`). A library of fewer than three shows what it has (CR 609.3); an empty one does nothing.
fn reveal_three_islands_to_hand_rest_to_bottom(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 3);
    if revealed.is_empty() {
        return Ok(());
    }
    g.reveal(you, &revealed);
    let island = g.words(item.object).subtype(Subtype::Island);
    let islands: Vec<ObjectId> = revealed.iter().copied().filter(|&c| g.chars(c).has_subtype(island)).collect();
    let rest: Vec<ObjectId> = revealed.iter().copied().filter(|c| !islands.contains(c)).collect();
    if !islands.is_empty() {
        g.return_to_hand_revealed(&islands);
    }
    let order = library::ask_library_order(g, you, item.object, &rest, DestinationKind::LibraryBottom)?;
    g.arrange_library(you, &[], &order);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        reveal_three_islands_to_hand_rest_to_bottom,
        "When this creature enters, reveal the top three cards of your library. Put all Island cards revealed this way into your hand and the rest on the bottom of your library in any order.",
    )],
    ..oracle::MERFOLK_WAYFINDER
};
