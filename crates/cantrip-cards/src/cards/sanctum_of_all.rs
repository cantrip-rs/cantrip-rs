use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, triggers};
use cantrip_oracle as oracle;

const SEARCH_LIBRARY: Question = Question::new(
    "SearchLibrary",
    "search your library as well as your graveyard for a Shrine card?",
    "What you find goes onto the battlefield, and you shuffle if you search your library",
    "Search both",
    "Graveyard only",
);

/// "A Shrine card", "Shrine" read through the words of the text (CR 612).
const SHRINE_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Shrine)]).called("Shrine");

/// "At the beginning of your upkeep, you may search your library and/or graveyard for a Shrine card and put it onto the
/// battlefield. If you search your library this way, shuffle." (CR 701.23, 701.24): the "may" first, then whether the library is
/// searched too (`library::search_zone_and_or_library_onto_battlefield`).
fn search_for_a_shrine(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        return Ok(());
    }
    let you = item.controller;
    library::search_zone_and_or_library_onto_battlefield(g, you, item.object, &[Zone::graveyard(you)], &SEARCH_LIBRARY, SHRINE_CARD)
}

/// "If a triggered ability of another Shrine you control triggers while you control six or more Shrines, that ability triggers an
/// additional time." (CR 603.2d): the source judged as it is when the ability triggers, and the Shrines counted then, this one
/// among them; "Shrine" read through this card's words (CR 612). Two Sanctums each add one.
fn another_shrine_with_six(q: &dyn Query, asker: &Asker, _: &Event, triggering: &Triggering) -> bool {
    let shrine = q.words(asker.source).subtype(Subtype::Shrine);
    triggering.of_a_permanent_controlled_by(asker.controller)
        && triggering.source != asker.source
        && q.chars(triggering.source).has_subtype(shrine)
        && q.permanents_of(asker.controller).into_iter().filter(|&id| q.chars(id).has_subtype(shrine)).count() >= 6
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        search_for_a_shrine,
        "At the beginning of your upkeep, you may search your library and/or graveyard for a Shrine card and put it onto the battlefield. If you search your library this way, shuffle.",
    )],
    additional_triggers: &[another_shrine_with_six],
    ..oracle::SANCTUM_OF_ALL
};
