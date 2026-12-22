use cantrip_api::*;
use cantrip_mechanics::statics::{attacks_each_combat_if_able, itself};
use cantrip_mechanics::{library, sacrifice_one_of, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for a Mountain card?", "It enters tapped, then you shuffle", "Search", "Don't search");

const MOUNTAIN_CARD: select::Selection = select::Selection::of(select::up_to(1), &[select::subtype_card(Subtype::Mountain)]).called("Mountain");

/// "You may search your library for a Mountain card, put that card onto the battlefield tapped, then shuffle" (CR 701.23a, 701.23b):
/// asked first, and a player who doesn't search doesn't shuffle.
fn may_search_for_a_mountain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if library::ask_may_search(g, item.controller, item.object, &ASK)? {
        library::find_to_battlefield(g, item.controller, item.object, MOUNTAIN_CARD, true)?;
    }
    Ok(())
}

/// "Sacrifice a Mountain" (CR 701.21a): one of its controller's choice, basic or not; the land type is a word of this card's text (CR
/// 612.2).
fn sacrifice_a_mountain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mountain = g.words(item.object).subtype(Subtype::Mountain);
    let mountains = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(mountain)).collect();
    sacrifice_one_of(g, item.controller, item.object, 1, mountains)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able.")],
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            may_search_for_a_mountain,
            "When this creature enters, you may search your library for a Mountain card, put that card onto the battlefield tapped, then shuffle.",
        ),
        triggered(triggers::THIS_LEAVES, sacrifice_a_mountain, "When this creature leaves the battlefield, sacrifice a Mountain."),
    ],
    ..oracle::ALPINE_GUIDE
};
