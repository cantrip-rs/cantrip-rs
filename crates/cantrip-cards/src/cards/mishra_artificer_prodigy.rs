use cantrip_api::*;
use cantrip_mechanics::library::search_zone_and_or_library_onto_battlefield;
use cantrip_mechanics::select::{same_name_as, up_to, Selection};
use cantrip_mechanics::triggers::ARTIFACT_SPELL_YOU_CAST;
use cantrip_oracle as oracle;

const SEARCH: Question = Question::new(
    "SearchLibraryForSameName",
    "search your library too, for a card with the same name as that spell?",
    "A card with that name, found in your graveyard, hand, or library, goes onto the battlefield. If you search your library, you shuffle",
    "Search all three",
    "Graveyard and hand only",
);

/// "You may search your graveyard, hand, and/or library for a card with the same name as that spell and put it onto the battlefield.
/// If you search your library this way, shuffle" (CR 701.23): one card at most, from all the zones searched at once. Its names are
/// those the spell has, or last had if it has left the stack (CR 201.2a, 608.2h), a copy's or an effect's names among them.
fn search_for_the_same_name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (you, Target::Object(spell)) = (item.controller, item.subject) else { return Ok(()) };
    let rule = Selection::new(up_to(1)).with(same_name_as(spell));
    search_zone_and_or_library_onto_battlefield(g, you, item.object, &[Zone::graveyard(you), Zone::hand(you)], &SEARCH, rule)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        ARTIFACT_SPELL_YOU_CAST,
        search_for_the_same_name,
        "Whenever you cast an artifact spell, you may search your graveyard, hand, and/or library for a card with the same name as that spell and put it onto the battlefield. If you search your library this way, shuffle.",
    )],
    ..oracle::MISHRA_ARTIFICER_PRODIGY
};
