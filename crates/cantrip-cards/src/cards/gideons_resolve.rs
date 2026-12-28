use cantrip_api::*;
use cantrip_mechanics::library::may_search_library_and_or_graveyard_named_to_hand;
use cantrip_mechanics::named_card_search;
use cantrip_mechanics::statics::CREATURES_YOU_CONTROL_GET_PLUS_ONE;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "When this enchantment enters, you may search your library and/or graveyard for a card named Gideon, Martial Paragon, reveal it, and put
/// it into your hand. If you search your library this way, shuffle." (CR 701.23, 701.20a, 701.24): the shared may search. "Creatures you
/// control get +1/+1" is the anthem static (CR 604.1, 613.4c), as on Gaea's Anthem.
fn enters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (may, ask, rule) = named_card_search!("Gideon, Martial Paragon");
    may_search_library_and_or_graveyard_named_to_hand(g, item.controller, item.object, may, ask, rule)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        enters,
        "When this enchantment enters, you may search your library and/or graveyard for a card named Gideon, Martial Paragon, reveal it, and put it into your hand. If you search your library this way, shuffle.",
    )],
    statics: &[CREATURES_YOU_CONTROL_GET_PLUS_ONE],
    ..oracle::GIDEONS_RESOLVE
};
