use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a card named Embermage Goblin?",
    "Reveal it and put it into your hand, then shuffle",
    "Search",
    "Don't search",
);

/// "When this creature enters, you may search your library for a card named Embermage Goblin, reveal it, put it into your hand, then
/// shuffle" (CR 701.23): asked first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_for_cards_named_to_hand(g, item, &CARD, select::up_to(1), &ASK)
}

/// "{T}: This creature deals 1 damage to any target." (CR 120.3)
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search,
            "When this creature enters, you may search your library for a card named Embermage Goblin, reveal it, put it into your hand, then shuffle.",
        ),
        ability(TAP, effects::damage_first_target::<1>, "{T}: This creature deals 1 damage to any target.").targets(&[targets::ANY]),
    ],
    ..oracle::EMBERMAGE_GOBLIN
};
