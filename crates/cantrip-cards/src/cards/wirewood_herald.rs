use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for an Elf card?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

const ELF_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Elf)]).called("Elf");

/// "You may search your library for an Elf card, reveal that card, put it into your hand, then shuffle" (CR 701.23). "Elf" is
/// read through this card's words (CR 612.2), and any Elf card will do, creature or not.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_hand(g, item, &ASK, ELF_CARD)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        search,
        "When this creature dies, you may search your library for an Elf card, reveal that card, put it into your hand, then shuffle.",
    )],
    ..oracle::WIREWOOD_HERALD
};
