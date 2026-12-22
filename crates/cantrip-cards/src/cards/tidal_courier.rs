use cantrip_api::*;
use cantrip_mechanics::effects::this_gains_flying;
use cantrip_mechanics::library::ask_library_order;
use cantrip_mechanics::{top_of_library, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, reveal the top four cards of your library. Put all Merfolk cards revealed this way into your hand
/// and the rest on the bottom of your library in any order." (CR 701.20a, 401.4): every card revealed is shown, the Merfolk cards
/// (read through the source's words, CR 612.2) all go to the hand with nothing chosen, and the player orders the rest, as
/// `ask_library_order` does, nobody asked when fewer than two remain. Merfolk cards are any cards with the type, not only permanents
/// you control.
fn reveal_four_merfolk_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let revealed = top_of_library(g, item.controller, 4);
    g.reveal(item.controller, &revealed);
    let merfolk_word = g.words(item.object).subtype(Subtype::Merfolk);
    let merfolk: Vec<ObjectId> = revealed.iter().copied().filter(|&c| g.chars(c).has_subtype(merfolk_word)).collect();
    let rest: Vec<ObjectId> = revealed.iter().copied().filter(|c| !merfolk.contains(c)).collect();
    g.return_to_hand_revealed(&merfolk);
    let order = ask_library_order(g, item.controller, item.object, &rest, DestinationKind::LibraryBottom)?;
    g.arrange_library(item.controller, &[], &order);
    Ok(())
}

/// "{3}{U}: This creature gains flying until end of turn." (CR 702.9a)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, reveal_four_merfolk_to_hand, "When this creature enters, reveal the top four cards of your library. Put all Merfolk cards revealed this way into your hand and the rest on the bottom of your library in any order."),
        ability(cost("{3}{U}"), this_gains_flying, "{3}{U}: This creature gains flying until end of turn."),
    ],
    ..oracle::TIDAL_COURIER
};
