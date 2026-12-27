use cantrip_api::*;
use cantrip_mechanics::{effects, lands, library, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Pirate card?",
    "Reveal it, then shuffle and put that card on top of your library",
    "Search",
    "Don't search",
);

const PIRATE_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Pirate)]).called("Pirate");

/// "When this creature enters, you may search your library for a Pirate card, reveal it, then shuffle and put that card on top"
/// (CR 701.23): asked first; declining looks at nothing and shuffles nothing.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_top(g, item, &ASK, PIRATE_CARD)
}

/// "Whenever another Pirate you control enters, each opponent loses 1 life." (CR 603.6a): "another" leaves out this creature entering.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search,
            "When this creature enters, you may search your library for a Pirate card, reveal it, then shuffle and put that card on top.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Pirate) }>),
            effects::each_opponent_loses_1_life,
            "Whenever another Pirate you control enters, each opponent loses 1 life.",
        ),
    ],
    ..oracle::FORERUNNER_OF_THE_COALITION
};
