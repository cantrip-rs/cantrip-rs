use cantrip_api::*;
use cantrip_mechanics::an_opponent_controls_more_lands;
use cantrip_mechanics::library::{ask_may_search, find_to_battlefield};
use cantrip_mechanics::select::PLAINS_CARD;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for a Plains card?", "Put it onto the battlefield, then shuffle", "Search", "Don't search");

/// "When this creature enters, if an opponent controls more lands than you, you may search your library for a Plains card, put it
/// onto the battlefield, then shuffle." (CR 603.4, 701.23). The intervening "if" is the ability's condition. The "may" is asked
/// first, so a declined search shuffles nothing. The Plains card enters untapped and need not be basic (ruling 2015-06-22).
fn may_search_for_a_plains_untapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may_search(g, item.controller, item.object, &ASK)? {
        find_to_battlefield(g, item.controller, item.object, PLAINS_CARD, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        may_search_for_a_plains_untapped,
        "When this creature enters, if an opponent controls more lands than you, you may search your library for a Plains card, put it onto the battlefield, then shuffle.",
    )
    .condition(an_opponent_controls_more_lands)],
    ..oracle::KNIGHT_OF_THE_WHITE_ORCHID
};
