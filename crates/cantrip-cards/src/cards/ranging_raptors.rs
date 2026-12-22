use cantrip_api::*;
use cantrip_mechanics::{lands, triggers::THIS_TAKES_DAMAGE};
use cantrip_oracle as oracle;

/// "you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle" (CR 701.23, 701.24):
/// the controller of the ability searches, and may find none. Enrage is an ability word (CR 207.2c): it triggers once for the
/// damage dealt to this creature at once (CR 510.2, 603.2c), and lethal damage still triggers it (CR 113.7a, 704.5g).
fn may_search_for_a_basic_land_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::may_fetch_basic(g, item.controller, item.object, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_TAKES_DAMAGE,
        may_search_for_a_basic_land_tapped,
        "Enrage \u{2014} Whenever this creature is dealt damage, you may search your library for a basic land card, put it onto the battlefield tapped, then shuffle.",
    )],
    ..oracle::RANGING_RAPTORS
};
