use cantrip_api::*;
use cantrip_mechanics::{choose, library, paradigm};
use cantrip_oracle as oracle;

/// "Exile cards from the top of your library until you exile cards with total mana value 4 or greater":
/// `library::exile_until_total_mana_value`. "You may cast any number of spells from among them without paying their mana
/// costs": `choose::cast_any_number_free`, cast as this spell resolves (CR 608.2g) at any timing; the lands among them are not
/// spells.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let exiled = library::exile_until_total_mana_value(g, you, 4);
    choose::cast_any_number_free(g, you, item.object, &exiled)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    paradigm: Some(paradigm::SPELL_ABILITY),
    delayed: &[paradigm::TRIGGER],
    ..oracle::IMPROVISATION_CAPSTONE
};
