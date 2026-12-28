use cantrip_api::*;
use cantrip_mechanics::{effects, library, lands, select, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for a Vampire card?",
    "Reveal it, then shuffle and put that card on top of your library",
    "Search",
    "Don't search",
);

const VAMPIRE_CARD: Selection = Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Vampire)]).called("Vampire");

/// "When this creature enters, you may search your library for a Vampire card, reveal it, then shuffle and put that card on top"
/// (CR 701.23): asked first; declining looks at nothing and shuffles nothing.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::may_search_to_top(g, item, &ASK, VAMPIRE_CARD)
}

/// "Whenever another Vampire you control enters, target creature gets +1/+1 until end of turn." (CR 603.6a, 611.2a): "another" leaves
/// out the Forerunner itself, a Vampire too, and a Vampire token counts.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, search, "When this creature enters, you may search your library for a Vampire card, reveal it, then shuffle and put that card on top."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Vampire) }>),
            effects::target_creature_gets::<1, 1>,
            "Whenever another Vampire you control enters, target creature gets +1/+1 until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::FORERUNNER_OF_THE_LEGION
};
