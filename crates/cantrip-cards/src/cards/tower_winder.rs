use cantrip_api::*;
use cantrip_mechanics::library::search_zone_and_or_library_to_hand;
use cantrip_mechanics::named_card_search;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, search your library and/or graveyard for a card named Command Tower, reveal it, and put it into your
/// hand. If you search your library this way, shuffle." (CR 701.23, 701.20a, 701.24): the mandatory form, the shared
/// `library::search_zone_and_or_library_to_hand` with the name's questions and rule.
fn enters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (_, ask, rule) = named_card_search!("Command Tower");
    search_zone_and_or_library_to_hand(g, item.controller, item.object, &[Zone::graveyard(item.controller)], ask, rule)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        enters,
        "When this creature enters, search your library and/or graveyard for a card named Command Tower, reveal it, and put it into your hand. If you search your library this way, shuffle.",
    )],
    ..oracle::TOWER_WINDER
};
