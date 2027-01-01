use cantrip_api::*;
use cantrip_mechanics::{an_opponent_controls_more_lands, lands, triggers};
use cantrip_oracle as oracle;

/// "You may search your library for a Plains card, put it onto the battlefield tapped, then shuffle." (CR 701.23): asked
/// first; declining skips the search and the shuffle.
fn search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::may_search_for_a_plains_tapped(g, item)?;
    Ok(())
}

/// Concealed Position (a flavor word, CR 207.2d). The intervening "if" is checked as it would trigger and again as it resolves
/// (CR 603.4).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        search,
        "Concealed Position \u{2014} When this creature enters, if an opponent controls more lands than you, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.",
    )
    .condition(an_opponent_controls_more_lands)],
    ..oracle::SPACE_MARINE_SCOUT
};
