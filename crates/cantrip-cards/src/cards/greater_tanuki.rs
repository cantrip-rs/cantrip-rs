use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Search your library for a basic land card, put it onto the battlefield tapped, then shuffle." (CR 701.23, 701.24):
/// the channel ability resolves from hand, the card already discarded as its cost.
fn search_basic_land_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{G}").and(DISCARD_THIS), search_basic_land_tapped, "Channel — {2}{G}, Discard this card: Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
        .from(ZoneKind::Hand)],
    ..oracle::GREATER_TANUKI
};
