use cantrip_api::*;
use cantrip_mechanics::{library, permanents_with_subtype_you_control, select, triggers};
use cantrip_oracle as oracle;

/// The question the controller answers first (CR 701.23): "you may search your library for an artifact card" (CR 603.5, 608.2c).
const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an artifact card?",
    "Reveal it, then shuffle. Put that card into your hand if you control an Assassin, otherwise on top of your library",
    "Search",
    "Don't search",
);

/// "You may search your library for an artifact card, reveal it, then shuffle. Put that card into your hand if you control an
/// Assassin. Otherwise, put that card on top of your library." (CR 701.23, 701.20, 608.2c): asked first, and declining skips the
/// search and the shuffle. Whether the controller has an Assassin is read as the ability resolves ("Assassin" a word of this card's
/// text, CR 612), so the Inventor counts if it is one itself; the card is found and revealed either way, only where it goes differs.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (you, source) = (item.controller, item.object);
    if !library::ask_may_search(g, you, source, &ASK)? {
        return Ok(());
    }
    let assassin = g.words(source).subtype(Subtype::Assassin);
    if permanents_with_subtype_you_control(g, you, assassin) > 0 {
        library::find_to_hand(g, you, source, select::ARTIFACT_CARD, true)?;
    } else {
        library::find_to_top(g, you, source, select::ARTIFACT_CARD, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "When this creature enters, you may search your library for an artifact card, reveal it, then shuffle. Put that card into your hand if you control an Assassin. Otherwise, put that card on top of your library.",
    )],
    ..oracle::LOYAL_INVENTOR
};
