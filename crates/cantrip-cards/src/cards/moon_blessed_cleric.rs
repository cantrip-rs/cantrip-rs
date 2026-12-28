use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an enchantment card?",
    "Reveal it, then shuffle and put that card on top of your library",
    "Search",
    "Don't search",
);

/// "You may search your library for an enchantment card, reveal it, then shuffle and put that card on top" (CR 701.23,
/// 701.20a): a declined search looks at nothing and shuffles nothing.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_top(g, item, &ASK, select::ENCHANTMENT_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        search,
        "Divine Intervention \u{2014} When this creature enters, you may search your library for an enchantment card, reveal it, then shuffle and put that card on top.",
    )],
    ..oracle::MOON_BLESSED_CLERIC
};
