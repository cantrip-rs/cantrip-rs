use cantrip_api::*;
use cantrip_mechanics::top_of_library;
use cantrip_mechanics::triggers::is_historic;
use cantrip_oracle as oracle;

/// "Historic" (CR 700.6): an artifact, a legendary card or a Saga, of the spell the card on top would be.
fn historic(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    is_historic(q, card)
}

/// Whether the top card of your library is historic (CR 700.6), by the characteristics it has there: the land play rule
/// applies only while it is.
fn top_is_historic(q: &dyn Query, asker: &Asker) -> bool {
    top_of_library(q, asker.controller, 1).first().is_some_and(|&top| is_historic(q, top))
}

/// "You may look at the top card of your library any time." (CR 401.2), "You may play historic lands and cast historic spells
/// from the top of your library." (CR 305.1, 601.3, 700.6) and "{T}: Add {U}."
pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpells(historic, None), PlayRule::While(top_is_historic, &[PlayRule::LibraryTopLands])],
    abilities: &[mana_ability(TAP, add(Mana::U), "{T}: Add {U}.")],
    ..oracle::CRYSTAL_SKULL_ISU_SPYGLASS
};
