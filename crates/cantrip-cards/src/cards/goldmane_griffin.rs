use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::named_card_search;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this creature enters, you may search your library and/or graveyard for a card named Ajani, Inspiring Leader, reveal it, and put
/// it into your hand. If you search your library this way, shuffle." (CR 701.23, 701.20a, 701.24): the shared
/// `library::may_search_library_and_or_graveyard_named_to_hand` with the name's questions and rule. Flying and vigilance are core keywords.
fn enters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (may, ask, rule) = named_card_search!("Ajani, Inspiring Leader");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        enters,
        "When this creature enters, you may search your library and/or graveyard for a card named Ajani, Inspiring Leader, reveal it, and put it into your hand. If you search your library this way, shuffle.",
    )],
    ..oracle::GOLDMANE_GRIFFIN
};
