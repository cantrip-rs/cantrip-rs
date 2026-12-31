use cantrip_api::*;
use cantrip_mechanics::library::{ask_may_search, find_to_battlefield};
use cantrip_mechanics::{lands, select, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for a land card?", "It enters tapped, then you shuffle", "Search", "Don't search");

/// "You may search your library for a land card, put it onto the battlefield tapped, then shuffle" (CR 701.23): asked first;
/// declining skips the search and the shuffle.
fn fetch_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may_search(g, item.controller, item.object, &ASK)? {
        find_to_battlefield(g, item.controller, item.object, select::LAND_CARD, true)?;
    }
    Ok(())
}

/// The power and toughness are a characteristic-defining ability (CR 604.3, 613.4a), so they work in every zone.
pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        lands::power_and_toughness_are_lands_you_control,
        "Ulvenwald Hydra's power and toughness are each equal to the number of lands you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        fetch_land,
        "When this creature enters, you may search your library for a land card, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::ULVENWALD_HYDRA
};
