use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, find_to_battlefield};
use cantrip_mechanics::{select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for an Equipment card?", "Put it onto the battlefield, then shuffle", "Search", "Don't search");

/// "You may search your library for an Equipment card, put it onto the battlefield, then shuffle" (CR 701.23): the "may" is asked
/// first, and a declined search shuffles nothing.
fn search_for_an_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may_search(g, item.controller, item.object, &ASK)? {
        find_to_battlefield(g, item.controller, item.object, select::EQUIPMENT_CARD, false)?;
    }
    Ok(())
}

/// "Untap it and all Samurai you control. After this phase, there is an additional combat phase" (CR 701.26b, 500.8): Godo, who
/// is no Samurai, and every permanent of that type (a word of this text, CR 612.2) you control, all untapped together.
fn untap_godo_and_your_samurai_and_add_a_combat_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let samurai = g.words(item.object).subtype(Subtype::Samurai);
    let mut them = g.permanents_of(item.controller);
    them.retain(|&id| id != item.object && g.chars(id).has_subtype(samurai));
    if g.is_on_battlefield(item.object) {
        them.push(item.object);
    }
    g.untap_together(&them);
    g.end_sentence();
    g.add_combat_phase();
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            search_for_an_equipment,
            "When Godo enters, you may search your library for an Equipment card, put it onto the battlefield, then shuffle.",
        ),
        triggered(
            triggers::THIS_ATTACKS_FOR_THE_FIRST_TIME_EACH_TURN,
            untap_godo_and_your_samurai_and_add_a_combat_phase,
            "Whenever Godo attacks for the first time each turn, untap it and all Samurai you control. After this phase, there is an additional combat phase.",
        ),
    ],
    ..oracle::GODO_BANDIT_WARLORD
};
