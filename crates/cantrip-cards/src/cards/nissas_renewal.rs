use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for up to three basic land cards, put them onto the battlefield tapped, then shuffle. You gain 7 life."
/// (CR 701.23, 701.24, 119.3): the search may find fewer, or none, and the life is gained either way.
fn search_three_basic_lands_tapped_and_gain_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield_tapped_then_gain_life(g, item, select::basic_land_cards(select::up_to(3)), 7)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_three_basic_lands_tapped_and_gain_seven),
    ..oracle::NISSAS_RENEWAL
};
